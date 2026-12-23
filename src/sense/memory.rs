use std::fs;

/// Percent of memory in use, from /proc/meminfo.
pub fn used() -> Option<f32> {
    parse_used(&fs::read_to_string("/proc/meminfo").ok()?)
}

/// Percent of the last ten seconds some task spent waiting on memory. None on
/// kernels built without pressure stall information.
pub fn pressure() -> Option<f32> {
    parse_pressure(&fs::read_to_string("/proc/pressure/memory").ok()?)
}

fn parse_used(meminfo: &str) -> Option<f32> {
    let field = |name: &str| -> Option<f32> {
        meminfo
            .lines()
            .find_map(|line| line.strip_prefix(name))?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    };
    let total = field("MemTotal:")?;
    let available = field("MemAvailable:")?;
    (total > 0.0).then(|| ((total - available) * 100.0 / total).clamp(0.0, 100.0))
}

fn parse_pressure(text: &str) -> Option<f32> {
    text.lines()
        .find_map(|line| line.strip_prefix("some "))?
        .split_whitespace()
        .find_map(|field| field.strip_prefix("avg10="))?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn used_is_what_is_not_available() {
        let meminfo = "MemTotal:       16000 kB\nMemFree:  100 kB\nMemAvailable:   4000 kB\n";
        assert_eq!(Some(75.0), parse_used(meminfo));
        assert_eq!(None, parse_used("MemTotal: 16000 kB\n"));
        assert_eq!(None, parse_used("MemTotal: 0 kB\nMemAvailable: 0 kB\n"));
    }

    #[test]
    fn pressure_is_the_ten_second_average() {
        let text = "some avg10=12.50 avg60=3.00 avg300=0.10 total=1\nfull avg10=9.00 avg60=1.00 avg300=0.00 total=1\n";
        assert_eq!(Some(12.5), parse_pressure(text));
        assert_eq!(None, parse_pressure(""));
    }
}
