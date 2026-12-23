use std::fs;
use std::path::{Path, PathBuf};

const SUPPLIES: &str = "/sys/class/power_supply";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Battery {
    /// Percent.
    pub level: f32,
    /// On mains power, whether or not there is any charging left to do.
    pub plugged: bool,
}

pub struct Gauge {
    path: PathBuf,
}

impl Gauge {
    pub fn find() -> Option<Self> {
        Self::find_in(Path::new(SUPPLIES))
    }

    /// The first battery that powers the computer, not one in a mouse or a headset.
    fn find_in(supplies: &Path) -> Option<Self> {
        let mut paths: Vec<_> = fs::read_dir(supplies)
            .ok()?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                read(path, "type").as_deref() == Some("Battery")
                    && read(path, "scope").as_deref() != Some("Device")
            })
            .collect();
        paths.sort();
        paths.into_iter().next().map(|path| Self { path })
    }

    pub fn read(&self) -> Option<Battery> {
        Some(Battery {
            level: read(&self.path, "capacity")?.parse().ok()?,
            // "Full" and "Not charging" are both sitting on the charger
            plugged: read(&self.path, "status")? != "Discharging",
        })
    }
}

fn read(path: &Path, file: &str) -> Option<String> {
    Some(fs::read_to_string(path.join(file)).ok()?.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_computers_battery_and_reads_it() {
        let root = std::env::temp_dir().join(format!("toothless-battery-{}", std::process::id()));
        let supply = |name: &str, files: &[(&str, &str)]| {
            let dir = root.join(name);
            fs::create_dir_all(&dir).unwrap();
            for (file, text) in files {
                fs::write(dir.join(file), format!("{text}\n")).unwrap();
            }
        };
        supply("ACAD", &[("type", "Mains"), ("online", "0")]);
        supply(
            "A-mouse",
            &[
                ("type", "Battery"),
                ("scope", "Device"),
                ("capacity", "5"),
                ("status", "Discharging"),
            ],
        );
        supply(
            "BAT1",
            &[
                ("type", "Battery"),
                ("capacity", "42"),
                ("status", "Discharging"),
            ],
        );

        let gauge = Gauge::find_in(&root).unwrap();
        assert_eq!(
            Some(Battery {
                level: 42.0,
                plugged: false
            }),
            gauge.read()
        );
        fs::write(root.join("BAT1/status"), "Full\n").unwrap();
        assert!(gauge.read().unwrap().plugged);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(None, gauge.read());
        assert!(Gauge::find_in(&root).is_none());
    }
}
