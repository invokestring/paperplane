use std::num::TryFromIntError;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UnixTime(pub i64);

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum UnixTimeError {
    #[error("timestamp seconds exceed the i64 range: {0}")]
    SecondsRange(#[from] TryFromIntError),
    #[error("timestamp {seconds} exceeds the platform SystemTime range")]
    SystemTimeRange { seconds: i64 },
    #[cfg(feature = "chrono")]
    #[error("timestamp {seconds} exceeds the chrono DateTime range")]
    ChronoRange { seconds: i64 },
    #[cfg(feature = "time")]
    #[error("timestamp exceeds the time OffsetDateTime range: {0}")]
    TimeRange(#[from] time::error::ComponentRange),
}

impl From<i64> for UnixTime {
    fn from(seconds: i64) -> Self {
        Self(seconds)
    }
}

impl From<UnixTime> for i64 {
    fn from(time: UnixTime) -> Self {
        time.0
    }
}

impl TryFrom<SystemTime> for UnixTime {
    type Error = UnixTimeError;

    fn try_from(time: SystemTime) -> Result<Self, Self::Error> {
        let seconds = match time.duration_since(UNIX_EPOCH) {
            Ok(duration) => i128::from(duration.as_secs()),
            Err(error) => {
                let duration = error.duration();
                -(i128::from(duration.as_secs()) + i128::from(duration.subsec_nanos() != 0))
            }
        };
        Ok(Self(i64::try_from(seconds)?))
    }
}

impl TryFrom<UnixTime> for SystemTime {
    type Error = UnixTimeError;

    fn try_from(time: UnixTime) -> Result<Self, Self::Error> {
        let duration = Duration::from_secs(time.0.unsigned_abs());
        let system = if time.0 < 0 {
            UNIX_EPOCH.checked_sub(duration)
        } else {
            UNIX_EPOCH.checked_add(duration)
        };
        system.ok_or(UnixTimeError::SystemTimeRange { seconds: time.0 })
    }
}

#[cfg(feature = "chrono")]
impl<Tz: chrono::TimeZone> From<chrono::DateTime<Tz>> for UnixTime {
    fn from(time: chrono::DateTime<Tz>) -> Self {
        Self(time.timestamp())
    }
}

#[cfg(feature = "chrono")]
impl TryFrom<UnixTime> for chrono::DateTime<chrono::Utc> {
    type Error = UnixTimeError;

    fn try_from(time: UnixTime) -> Result<Self, Self::Error> {
        Self::from_timestamp(time.0, 0).ok_or(UnixTimeError::ChronoRange { seconds: time.0 })
    }
}

#[cfg(feature = "time")]
impl From<time::OffsetDateTime> for UnixTime {
    fn from(time: time::OffsetDateTime) -> Self {
        Self(time.unix_timestamp())
    }
}

#[cfg(feature = "time")]
impl TryFrom<UnixTime> for time::OffsetDateTime {
    type Error = UnixTimeError;

    fn try_from(time: UnixTime) -> Result<Self, Self::Error> {
        Self::from_unix_timestamp(time.0).map_err(UnixTimeError::from)
    }
}
