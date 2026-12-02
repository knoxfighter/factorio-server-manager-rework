use factorio_version::Version;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum VersionSelector {
    Stable,
    Experimental,
    Version(Version),
}

impl From<Version> for VersionSelector {
    fn from(value: Version) -> Self {
        VersionSelector::Version(value)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LatestReleases {
    pub stable: Channel,
    pub experimental: Channel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Channel {
    pub alpha: Version,
    pub demo: Version,
    pub expansion: Version,
    pub headless: Version,
}
