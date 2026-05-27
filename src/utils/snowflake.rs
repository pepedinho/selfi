use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use super::DISCORD_EPOCH;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnowFlake(pub u64);

impl SnowFlake {
    pub fn new(id: u64) -> Self {
        SnowFlake(id)
    }

    pub fn timestamp(&self) -> u64 {
        (self.0 >> 22) + DISCORD_EPOCH
    }

    pub fn worker_id(&self) -> u8 {
        ((self.0 & 0x3E0000) >> 17) as u8
    }

    pub fn process_id(&self) -> u8 {
        ((self.0 & 0x1F000) >> 12) as u8
    }

    pub fn increment(&self) -> u16 {
        (self.0 & 0xFFF) as u16
    }
}

impl From<u64> for SnowFlake {
    fn from(value: u64) -> Self {
        SnowFlake(value)
    }
}

impl From<SnowFlake> for u64 {
    fn from(value: SnowFlake) -> Self {
        value.0
    }
}

impl FromStr for SnowFlake {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(SnowFlake(s.parse()?))
    }
}

impl From<&str> for SnowFlake {
    fn from(value: &str) -> Self {
        SnowFlake(value.parse().unwrap_or(0))
    }
}

impl Serialize for SnowFlake {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for SnowFlake {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct SnowFlakeVisitor;

        impl<'de> serde::de::Visitor<'de> for SnowFlakeVisitor {
            type Value = SnowFlake;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a string containing a uint64 snowflake")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                v.parse().map(SnowFlake).map_err(serde::de::Error::custom)
            }
        }

        deserializer.deserialize_str(SnowFlakeVisitor)
    }
}

impl fmt::Display for SnowFlake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
