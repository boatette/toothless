//! What time of year it is, for the odd celebration.

/// Whether it's Snoggletog, the Vikings' midwinter feast: 24 to 26 December.
pub fn snoggletog() -> bool {
    today().is_some_and(is_snoggletog)
}

fn is_snoggletog((month, day): (i32, i32)) -> bool {
    month == 12 && (24..=26).contains(&day)
}

/// The month and day where the computer is, both from 1.
fn today() -> Option<(i32, i32)> {
    // SAFETY: time takes a null pointer, and localtime_r fills in a tm that's all plain
    // numbers and a pointer nothing here reads
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut local: libc::tm = std::mem::zeroed();
        (!libc::localtime_r(&now, &mut local).is_null()).then(|| (local.tm_mon + 1, local.tm_mday))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snoggletog_is_three_days_in_december() {
        let days = (1..=12)
            .flat_map(|month| (1..=31).map(move |day| (month, day)))
            .filter(|&date| is_snoggletog(date));
        assert_eq!(vec![(12, 24), (12, 25), (12, 26)], days.collect::<Vec<_>>());
    }

    #[test]
    fn knows_the_date() {
        let (month, day) = today().unwrap();
        assert!((1..=12).contains(&month) && (1..=31).contains(&day));
    }
}
