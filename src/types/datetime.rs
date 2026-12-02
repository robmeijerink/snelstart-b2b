use jiff::civil;
use jiff::tz::TimeZone;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::ValidationError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime(civil::DateTime);

impl DateTime {
    pub fn new(value: civil::DateTime) -> Self {
        Self(value)
    }

    pub fn value(self) -> civil::DateTime {
        self.0
    }

    pub fn date(self) -> civil::Date {
        self.0.date()
    }
}

impl From<civil::DateTime> for DateTime {
    fn from(value: civil::DateTime) -> Self {
        Self(value)
    }
}

impl From<civil::Date> for DateTime {
    fn from(value: civil::Date) -> Self {
        Self(value.to_datetime(civil::Time::midnight()))
    }
}

impl std::fmt::Display for DateTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Serialize for DateTime {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl std::str::FromStr for DateTime {
    type Err = ValidationError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        if let Ok(value) = raw.parse::<civil::DateTime>() {
            return Ok(Self(value));
        }
        raw.parse::<jiff::Timestamp>()
            .map(|at| Self(TimeZone::UTC.to_datetime(at)))
            .map_err(|_| ValidationError::new("date-time", "unrecognized format"))
    }
}

impl<'de> Deserialize<'de> for DateTime {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(d)?;
        raw.parse()
            .map_err(|_| serde::de::Error::custom(format!("unrecognized date-time: {raw}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<DateTime, serde_json::Error> {
        serde_json::from_str(&format!("\"{s}\""))
    }

    #[test]
    fn reads_the_format_snelstart_documents() {
        let t = parse("2018-08-07T06:24:48.12").unwrap();
        assert_eq!(t.to_string(), "2018-08-07T06:24:48.12");
    }

    #[test]
    fn reads_without_fraction_and_plain_dates() {
        assert_eq!(
            parse("2018-08-07T06:24:48").unwrap().to_string(),
            "2018-08-07T06:24:48"
        );
        assert_eq!(
            parse("2018-08-07").unwrap().date().to_string(),
            "2018-08-07"
        );
    }

    #[test]
    fn offsets_are_dropped_not_converted() {
        assert_eq!(
            parse("2018-08-07T06:24:48+02:00").unwrap().to_string(),
            "2018-08-07T06:24:48"
        );
    }

    #[test]
    fn a_utc_marker_keeps_the_utc_wall_clock() {
        assert_eq!(
            parse("2018-08-07T06:24:48Z").unwrap().to_string(),
            "2018-08-07T06:24:48"
        );
    }

    #[test]
    fn parses_from_a_plain_string() {
        assert_eq!(
            "2024-01-31".parse::<DateTime>().unwrap().date().to_string(),
            "2024-01-31"
        );
        assert!("31-01-2024".parse::<DateTime>().is_err());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse("yesterday").is_err());
    }

    #[test]
    fn roundtrips() {
        let t = parse("2020-01-02T03:04:05").unwrap();
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(serde_json::from_str::<DateTime>(&json).unwrap(), t);
    }
}
