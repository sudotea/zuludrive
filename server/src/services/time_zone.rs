use jiff::Timestamp;
use jiff::tz::TimeZone;

pub fn is_known(name: &str) -> bool {
    TimeZone::get(name).is_ok()
}

pub fn utc_offset_seconds(name: &str, unix_seconds: i64) -> i64 {
    if name.is_empty() {
        return 0;
    }
    let Ok(zone) = TimeZone::get(name) else {
        return 0;
    };
    let Ok(timestamp) = Timestamp::from_second(unix_seconds) else {
        return 0;
    };
    i64::from(zone.to_offset(timestamp).seconds())
}

#[cfg(test)]
mod tests {
    use super::*;

    const JANUARY_2025: i64 = 1_736_000_000;
    const JULY_2025: i64 = 1_752_000_000;

    #[test]
    fn known_and_unknown_names() {
        assert!(is_known("UTC"));
        assert!(is_known("Europe/Berlin"));
        assert!(is_known("America/New_York"));
        assert!(!is_known("Mars/Olympus_Mons"));
    }

    #[test]
    fn offsets_follow_daylight_saving() {
        assert_eq!(utc_offset_seconds("Europe/Berlin", JANUARY_2025), 3600);
        assert_eq!(utc_offset_seconds("Europe/Berlin", JULY_2025), 7200);
        assert_eq!(utc_offset_seconds("", JULY_2025), 0);
        assert_eq!(utc_offset_seconds("Not/AZone", JULY_2025), 0);
    }
}
