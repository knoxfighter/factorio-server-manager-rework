use crate::{ParseError, Version};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use std::fmt::{Display, Formatter};
use std::str::FromStr;

#[cfg(feature = "diesel")]
use diesel::{
    backend::Backend,
    deserialize::{FromSql, FromSqlRow},
    expression::AsExpression,
    serialize::{IsNull, Output, ToSql},
    sql_types::Text,
    sqlite::Sqlite,
};

const STABLE: &str = "stable";
const EXPERIMENTAL: &str = "experimental";

#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, DeserializeFromStr, SerializeDisplay,
)]
#[cfg_attr(feature = "diesel", derive(AsExpression, FromSqlRow))]
#[cfg_attr(feature = "diesel", diesel(sql_type = Text))]
pub enum VersionTarget {
    Stable,
    Experimental,
    Version(Version),
}

impl From<Version> for VersionTarget {
    fn from(value: Version) -> Self {
        VersionTarget::Version(value)
    }
}

impl Display for VersionTarget {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            VersionTarget::Stable => write!(f, "{}", STABLE),
            VersionTarget::Experimental => write!(f, "{}", EXPERIMENTAL),
            VersionTarget::Version(version) => write!(f, "{}", version),
        }
    }
}

impl FromStr for VersionTarget {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            STABLE => Ok(VersionTarget::Stable),
            EXPERIMENTAL => Ok(VersionTarget::Experimental),
            _ => Version::from_str(s).map(VersionTarget::Version),
        }
    }
}

#[cfg(feature = "diesel")]
impl ToSql<Text, Sqlite> for VersionTarget {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Sqlite>) -> diesel::serialize::Result {
        out.set_value(self.to_string());
        Ok(IsNull::No)
    }
}

#[cfg(feature = "diesel")]
impl<DB: Backend> FromSql<Text, DB> for VersionTarget
where
    *const str: FromSql<Text, DB>,
{
    fn from_sql(bytes: DB::RawValue<'_>) -> diesel::deserialize::Result<Self> {
        let s = <*const str as FromSql<Text, DB>>::from_sql(bytes)?;
        // UNSAFE: Pointer is valid for the lifetime of `bytes`.
        Ok(Self::from_str(unsafe { &*s })?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn parse() {
        assert_eq!(
            VersionTarget::from_str("1.2.3").unwrap(),
            VersionTarget::Version([1, 2, 3].into())
        );
        assert_eq!(
            VersionTarget::from_str("2.25.100").unwrap(),
            VersionTarget::Version([2, 25, 100].into())
        );
        assert_eq!(
            VersionTarget::from_str("stable").unwrap(),
            VersionTarget::Stable
        );
        assert_eq!(
            VersionTarget::from_str("experimental").unwrap(),
            VersionTarget::Experimental
        );

        assert!(VersionTarget::from_str("1.2").is_err());
        assert!(VersionTarget::from_str("1.2.3.4").is_err());
        assert!(VersionTarget::from_str("").is_err());
        assert!(VersionTarget::from_str("a.b.c").is_err());
        assert!(VersionTarget::from_str("abc").is_err());
    }

    #[test]
    fn serde_serialize() {
        assert_eq!(
            serde_json::to_string(&VersionTarget::Version([1, 2, 3].into())).unwrap(),
            "\"1.2.3\""
        );
        assert_eq!(
            serde_json::to_string(&VersionTarget::Stable).unwrap(),
            "\"stable\""
        );
        assert_eq!(
            serde_json::to_string(&VersionTarget::Experimental).unwrap(),
            "\"experimental\""
        );
    }

    #[test]
    fn serde_deserialize() {
        assert_eq!(
            serde_json::from_str::<VersionTarget>("\"1.2.3\"").unwrap(),
            VersionTarget::Version([1, 2, 3].into())
        );
        assert_eq!(
            serde_json::from_str::<VersionTarget>("\"stable\"").unwrap(),
            VersionTarget::Stable
        );
        assert_eq!(
            serde_json::from_str::<VersionTarget>("\"experimental\"").unwrap(),
            VersionTarget::Experimental
        );

        assert!(serde_json::from_str::<VersionTarget>("\"1.2\"").is_err());
        assert!(serde_json::from_str::<VersionTarget>("\"1.2.3.4\"").is_err());
        assert!(serde_json::from_str::<VersionTarget>("\"\"").is_err());
        assert!(serde_json::from_str::<VersionTarget>("\"a.b.c\"").is_err());
        assert!(serde_json::from_str::<VersionTarget>("\"aeugflb\"").is_err());
    }
}
