pub mod snowflake;
pub use snowflake::SnowFlake;

use chrono::{DateTime, Utc};

pub const DISCORD_EPOCH: u64 = 1420070400000;

pub fn now() -> u64 {
    chrono::Utc::now().timestamp_millis() as u64
}

pub fn timestamp_to_datetime(timestamp: u64) -> DateTime<Utc> {
    let seconds = (timestamp / 1000) as i64;
    let nsecs = ((timestamp % 1000) * 1_000_000) as u32;
    DateTime::from_timestamp(seconds, nsecs).unwrap_or_default()
}
