use std::time::{Duration, SystemTime, UNIX_EPOCH};

use paperplane_types::UnixTime;

#[test]
fn unix_time_preserves_the_complete_integer_wire_range() {
    for seconds in [i64::MIN, -1, 0, 1, 1_700_000_000, i64::MAX] {
        let time = UnixTime::from(seconds);
        assert_eq!(time.0, seconds);
        assert_eq!(i64::from(time), seconds);
        assert_eq!(serde_json::to_string(&time).unwrap(), seconds.to_string());
        assert_eq!(
            serde_json::from_str::<UnixTime>(&seconds.to_string()).unwrap(),
            time
        );
    }
    for value in ["null", "true", "1.5", "\"0\"", "9223372036854775808"] {
        assert!(serde_json::from_str::<UnixTime>(value).is_err());
    }
}

#[test]
fn system_time_conversions_handle_both_sides_of_the_epoch() {
    for seconds in [-2_208_988_800_i64, -1, 0, 1, 4_102_444_800] {
        let unix = UnixTime(seconds);
        let system = SystemTime::try_from(unix).unwrap();
        assert_eq!(UnixTime::try_from(system).unwrap(), unix);
    }
    assert_eq!(SystemTime::try_from(UnixTime(0)).unwrap(), UNIX_EPOCH);
}

#[test]
fn fractional_system_times_round_down_to_unix_seconds() {
    for (system, seconds) in [
        (UNIX_EPOCH + Duration::from_nanos(1), 0),
        (UNIX_EPOCH + Duration::new(1, 999_999_999), 1),
        (UNIX_EPOCH - Duration::from_micros(1), -1),
        (UNIX_EPOCH - Duration::new(1, 1_000), -2),
    ] {
        assert_eq!(UnixTime::try_from(system).unwrap(), UnixTime(seconds));
    }
}

#[test]
fn platform_system_time_limits_return_errors_instead_of_panicking() {
    for seconds in [i64::MIN, i64::MAX] {
        let expected = if seconds < 0 {
            UNIX_EPOCH.checked_sub(Duration::from_secs(seconds.unsigned_abs()))
        } else {
            UNIX_EPOCH.checked_add(Duration::from_secs(seconds.unsigned_abs()))
        };
        match expected {
            Some(system) => assert_eq!(SystemTime::try_from(UnixTime(seconds)).unwrap(), system),
            None => assert!(SystemTime::try_from(UnixTime(seconds)).is_err()),
        }
    }
    if let Some(system) = UNIX_EPOCH.checked_add(Duration::from_secs(u64::MAX)) {
        assert!(UnixTime::try_from(system).is_err());
    }
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_conversions_keep_seconds_and_reject_out_of_range_timestamps() {
    use chrono::{DateTime, FixedOffset, TimeZone, Utc};

    for seconds in [-1, 0, 1, 1_700_000_000] {
        let date = DateTime::<Utc>::try_from(UnixTime(seconds)).unwrap();
        assert_eq!(date.timestamp(), seconds);
        assert_eq!(UnixTime::from(date), UnixTime(seconds));
    }
    let date = FixedOffset::east_opt(3_600)
        .unwrap()
        .timestamp_opt(-1, 500_000_000)
        .unwrap();
    assert_eq!(UnixTime::from(date), UnixTime(-1));
    assert!(DateTime::<Utc>::try_from(UnixTime(i64::MAX)).is_err());
    assert!(DateTime::<Utc>::try_from(UnixTime(i64::MIN)).is_err());
}

#[cfg(feature = "time")]
#[test]
fn time_conversions_keep_seconds_and_reject_out_of_range_timestamps() {
    use time::OffsetDateTime;

    for seconds in [-1, 0, 1, 1_700_000_000] {
        let date = OffsetDateTime::try_from(UnixTime(seconds)).unwrap();
        assert_eq!(date.unix_timestamp(), seconds);
        assert_eq!(UnixTime::from(date), UnixTime(seconds));
    }
    assert_eq!(
        UnixTime::from(OffsetDateTime::from_unix_timestamp_nanos(-1).unwrap()),
        UnixTime(-1)
    );
    assert!(OffsetDateTime::try_from(UnixTime(i64::MAX)).is_err());
    assert!(OffsetDateTime::try_from(UnixTime(i64::MIN)).is_err());
}
