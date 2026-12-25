use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use factorio_version::Version;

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

// read user to only allow logged in access
#[get("/api/factorio_versions", _user: crate::backend::models::users::User, state: axum::Extension<crate::backend::AppState>)]
pub(crate) async fn get_factorio_versions() -> ServerFnResult<Vec<Version>> {
    use crate::backend::error::BackendError;

    Ok(state
        .manager
        .cache()
        .get_available_versions()
        .await
        .map_err(BackendError::from)?
        .keys()
        .map(|v| (*v).into())
        .collect::<Vec<Version>>())
}

// read user to only allow logged in access
#[get("/api/factorio_releases", _user: crate::backend::models::users::User)]
pub(crate) async fn fetch_releases() -> ServerFnResult<LatestReleases> {
    use crate::backend::error::BackendError;

    Ok(reqwest::get("https://factorio.com/api/latest-releases")
        .await
        .map_err(BackendError::from)?
        .error_for_status()
        .map_err(BackendError::from)?
        .json::<LatestReleases>()
        .await
        .map_err(BackendError::from)?)
}
