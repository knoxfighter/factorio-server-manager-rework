use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::num::ParseIntError;
use std::str::FromStr;

#[cfg(feature = "diesel")]
use diesel::{
    backend::Backend,
    deserialize::{FromSqlRow, FromSql},
    expression::AsExpression,
    serialize::{IsNull, Output, ToSql},
    sql_types::Text,
    sqlite::Sqlite,
};

#[derive(PartialOrd, PartialEq, Ord, Eq, Debug, Copy, Clone, Hash)]
#[cfg_attr(feature = "diesel", derive(AsExpression, FromSqlRow))]
#[cfg_attr(feature = "diesel", diesel(sql_type = Text))]
pub struct Version([u16; 3]);

impl Version {
    pub fn major(&self) -> u16 {
        self.0[0]
    }

    pub fn minor(&self) -> u16 {
        self.0[1]
    }

    pub fn patch(&self) -> u16 {
        self.0[2]
    }
}

impl From<[u16; 3]> for Version {
    fn from(value: [u16; 3]) -> Self {
        Self(value)
    }
}

impl From<Version> for [u16; 3] {
    fn from(value: Version) -> Self {
        value.0
    }
}

impl Display for Version {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0[0], self.0[1], self.0[2])
    }
}

impl FromStr for Version {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut iter = s
            .splitn(3, '.')
            .map(|part| part.parse().map_err(ParseError::ParseInt));

        let mut next = || iter.next().ok_or(ParseError::Missing).flatten();

        Ok(Self([next()?, next()?, next()?]))
    }
}

impl Serialize for Version {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct VersionVisitor;

        impl serde::de::Visitor<'_> for VersionVisitor {
            type Value = Version;

            fn expecting(&self, f: &mut Formatter) -> std::fmt::Result {
                f.write_str("a version string in the form \"2.1.5\"")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                v.parse().map_err(E::custom)
            }
        }

        deserializer.deserialize_str(VersionVisitor)
    }
}

#[derive(Debug)]
pub enum ParseError {
    ParseInt(ParseIntError),
    Missing,
}

impl Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        use ParseError::*;
        match self {
            ParseInt(e) => {
                write!(f, "invalid version part: {e}")
            }
            Missing => {
                write!(f, "incomplete version")
            }
        }
    }
}

impl Error for ParseError {}

#[cfg(feature = "diesel")]
impl ToSql<Text, Sqlite> for Version {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Sqlite>) -> diesel::serialize::Result {
        out.set_value(self.to_string());
        Ok(IsNull::No)
    }
}

#[cfg(feature = "diesel")]
impl<DB: Backend> FromSql<Text, DB> for Version where *const str: FromSql<Text, DB> {
    fn from_sql(bytes: DB::RawValue<'_>) -> diesel::deserialize::Result<Self> {
        let s = <*const str as FromSql<Text, DB>>::from_sql(bytes)?;
        // UNSAFE: Pointer is valid for the lifetime of `bytes`.
        Ok(Version::from_str(unsafe {&*s})?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parse() {
        assert_eq!(Version::from_str("1.2.3").unwrap(), [1,2,3].into());
        assert_eq!(Version::from_str("2.25.100").unwrap(), [2, 25, 100].into());

        assert!(Version::from_str("1.2").is_err());
        assert!(Version::from_str("1.2.3.4").is_err());
        assert!(Version::from_str("").is_err());
        assert!(Version::from_str("a.b.c").is_err());
    }

    #[test]
    fn version_serde_serialize() {
        let v: Version = [1,2,3].into();
        assert_eq!(serde_json::to_string(&v).unwrap(), "\"1.2.3\"");
    }

    #[test]
    fn version_serde_deserialize() {
        let v: Version = serde_json::from_str("\"1.2.3\"").unwrap();
        assert_eq!(v, [1,2,3].into());

        assert!(serde_json::from_str::<Version>("\"1.2\"").is_err());
        assert!(serde_json::from_str::<Version>("\"1.2.3.4\"").is_err());
        assert!(serde_json::from_str::<Version>("\"\"").is_err());
        assert!(serde_json::from_str::<Version>("\"a.b.c\"").is_err());
    }
}
