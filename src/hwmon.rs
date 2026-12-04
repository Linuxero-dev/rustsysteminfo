//! Sensores de temperatura de `/sys/class/hwmon` (CPU, GPU y disco) y uso de
//! la GPU, localizados por el nombre del chip y no por el modelo de hardware.
//! Los ficheros se resuelven una vez y luego solo se releen.

use std::fs;
use std::path::{Path, PathBuf};

/// Chips preferidos (en orden de prioridad) y etiquetas de la lectura principal.
pub struct Kind {
    pub chips: &'static [&'static str],
    pub labels: &'static [&'static str],
}

pub const CPU: Kind = Kind {
    chips: &["k10temp", "coretemp", "zenpower", "cpu_thermal", "acpitz"],
    labels: &["Tctl", "Tdie", "Package id 0", "CPU"],
};
/// `amdgpu` y `radeon` (AMD), `nouveau` (NVIDIA libre), `xe` e `i915` (Intel).
/// El driver propietario de NVIDIA no usa hwmon.
pub const GPU: Kind = Kind {
    chips: &["amdgpu", "radeon", "nouveau", "xe", "i915"],
    labels: &["edge", "GPU"],
};
/// NVMe siempre; SATA y HDD solo si el kernel tiene cargado `drivetemp`.
pub const DISK: Kind = Kind {
    chips: &["nvme", "drivetemp"],
    labels: &["Composite"],
};

fn text(p: impl AsRef<Path>) -> Option<String> {
    let s = fs::read_to_string(p).ok()?;
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

/// Una GPU en reposo profundo (D3cold) se despertaría al leerla: no se toca.
fn awake(dir: &Path) -> bool {
    text(dir.join("power/runtime_status")).map_or(true, |s| s == "active")
}

/// Temperatura en °C (redondeada) del fichero `temp*_input`, o `None` si el
/// valor es absurdo o el dispositivo está dormido.
pub fn celsius(input: &Path) -> Option<i64> {
    if !input.parent().map_or(true, |h| awake(&h.join("device"))) {
        return None;
    }
    let milli: i64 = text(input)?.parse().ok()?;
    (1..=150_000)
        .contains(&milli)
        .then(|| (milli as f64 / 1000.0).round() as i64)
}

/// Fichero de temperatura del mejor chip de `kind` bajo `root` (normalmente
/// `/sys/class/hwmon`): el de mayor prioridad en `chips`, y dentro del chip la
/// lectura con etiqueta conocida o, si no, `temp1_input`.
pub fn sensor(root: &Path, kind: &Kind) -> Option<PathBuf> {
    let mut best: Option<(usize, PathBuf)> = None;
    let mut entries: Vec<_> = fs::read_dir(root).ok()?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let Some(rank) = text(p.join("name")).and_then(|n| kind.chips.iter().position(|c| *c == n))
        else {
            continue;
        };
        if best.as_ref().is_some_and(|(r, _)| *r <= rank) {
            continue;
        }
        let labelled = (1..=8).find_map(|i| {
            let label = text(p.join(format!("temp{i}_label")))?;
            kind.labels
                .contains(&label.as_str())
                .then(|| p.join(format!("temp{i}_input")))
        });
        let file = labelled.unwrap_or_else(|| p.join("temp1_input"));
        if celsius(&file).is_some() {
            best = Some((rank, file));
        }
    }
    best.map(|(_, f)| f)
}

/// Fichero `gpu_busy_percent` (AMD) de la primera tarjeta que lo expone.
pub fn gpu_busy_file(drm: &Path) -> Option<PathBuf> {
    let mut cards: Vec<_> = fs::read_dir(drm).ok()?.flatten().collect();
    cards.sort_by_key(|e| e.file_name());
    cards.into_iter().find_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        if !n.starts_with("card") || n.contains('-') {
            return None;
        }
        let f = e.path().join("device/gpu_busy_percent");
        f.is_file().then_some(f)
    })
}

/// Uso de la GPU (0.0 a 1.0), sin despertarla si está dormida.
pub fn gpu_busy(file: &Path) -> Option<f64> {
    if !file.parent().is_some_and(awake) {
        return None;
    }
    let pct: f64 = text(file)?.parse().ok()?;
    (0.0..=100.0).contains(&pct).then_some(pct / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    fn root(name: &str) -> PathBuf {
        let r = env::temp_dir().join(format!("rsi-hwmon-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&r);
        fs::create_dir_all(&r).unwrap();
        r
    }

    fn put(root: &Path, dir: &str, file: &str, txt: &str) {
        fs::create_dir_all(root.join(dir)).unwrap();
        fs::write(root.join(dir).join(file), txt).unwrap();
    }

    #[test]
    fn each_kind_finds_its_own_chip() {
        let r = root("kinds");
        put(&r, "hwmon0", "name", "acpitz\n");
        put(&r, "hwmon0", "temp1_input", "20000\n");
        put(&r, "hwmon1", "name", "nvme\n");
        put(&r, "hwmon1", "temp1_label", "Composite\n");
        put(&r, "hwmon1", "temp1_input", "41850\n");
        put(&r, "hwmon4", "name", "k10temp\n");
        put(&r, "hwmon4", "temp1_label", "Tctl\n");
        put(&r, "hwmon4", "temp1_input", "54500\n");
        put(&r, "hwmon7", "name", "amdgpu\n");
        put(&r, "hwmon7", "temp1_label", "edge\n");
        put(&r, "hwmon7", "temp1_input", "48000\n");
        put(&r, "hwmon7", "temp2_label", "junction\n");
        put(&r, "hwmon7", "temp2_input", "90000\n");
        let c = |k: &Kind| sensor(&r, k).and_then(|f| celsius(&f));
        assert_eq!(c(&CPU), Some(55)); // k10temp gana a acpitz
        assert_eq!(c(&GPU), Some(48)); // "edge", no "junction"
        assert_eq!(c(&DISK), Some(42));
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn missing_absurd_or_unreadable_sensors_are_skipped() {
        let r = root("bad");
        put(&r, "hwmon0", "name", "amdgpu\n");
        put(&r, "hwmon0", "temp1_input", "0\n");
        put(&r, "hwmon1", "name", "nvme\n"); // sin temp1_input
        put(&r, "hwmon2", "name", "k10temp\n");
        put(&r, "hwmon2", "temp1_input", "no-es-un-numero\n");
        assert!(sensor(&r, &GPU).is_none());
        assert!(sensor(&r, &DISK).is_none());
        assert!(sensor(&r, &CPU).is_none());
        assert!(sensor(&r.join("no-existe"), &CPU).is_none());
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn a_sleeping_gpu_is_never_read() {
        let r = root("sleep");
        put(&r, "hwmon0", "name", "amdgpu\n");
        put(&r, "hwmon0", "temp1_input", "48000\n");
        put(&r, "hwmon0/device/power", "runtime_status", "active\n");
        let f = sensor(&r, &GPU).unwrap();
        assert_eq!(celsius(&f), Some(48));
        put(&r, "hwmon0/device/power", "runtime_status", "suspended\n");
        assert_eq!(celsius(&f), None);
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn gpu_busy_is_read_as_a_fraction() {
        let r = root("busy");
        put(&r, "card0/device", "gpu_busy_percent", "37\n");
        put(&r, "card0-DP-1/device", "gpu_busy_percent", "99\n");
        let f = gpu_busy_file(&r).unwrap();
        assert!(f.starts_with(r.join("card0")));
        assert_eq!(gpu_busy(&f), Some(0.37));
        put(&r, "card0/device", "gpu_busy_percent", "500\n");
        assert_eq!(gpu_busy(&f), None);
        put(&r, "card0/device/power", "runtime_status", "suspended\n");
        put(&r, "card0/device", "gpu_busy_percent", "10\n");
        assert_eq!(gpu_busy(&f), None);
        assert!(gpu_busy_file(&r.join("no-existe")).is_none());
        let _ = fs::remove_dir_all(&r);
    }
}
