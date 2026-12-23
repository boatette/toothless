use std::fs;
use std::path::{Path, PathBuf};

const HWMON: &str = "/sys/class/hwmon";
/// CPU sensor drivers: Intel, AMD, and what most ARM boards call theirs.
const DRIVERS: [&str; 4] = ["coretemp", "k10temp", "zenpower", "cpu_thermal"];

pub struct Thermometer {
    path: PathBuf,
}

impl Thermometer {
    pub fn find() -> Option<Self> {
        Self::find_in(Path::new(HWMON))
    }

    fn find_in(hwmon: &Path) -> Option<Self> {
        fs::read_dir(hwmon)
            .ok()?
            .flatten()
            .find(|entry| {
                fs::read_to_string(entry.path().join("name"))
                    .is_ok_and(|name| DRIVERS.contains(&name.trim()))
            })
            // the first input is the whole package
            .map(|entry| entry.path().join("temp1_input"))
            .filter(|path| path.exists())
            .map(|path| Self { path })
    }

    /// Degrees Celsius.
    pub fn read(&self) -> Option<f32> {
        parse(&fs::read_to_string(&self.path).ok()?)
    }
}

fn parse(millidegrees: &str) -> Option<f32> {
    Some(millidegrees.trim().parse::<f32>().ok()? / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_millidegrees() {
        assert_eq!(Some(67.0), parse("67000\n"));
        assert_eq!(None, parse(""));
    }
}
