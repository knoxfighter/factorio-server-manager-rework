use crate::components::combobox::*;
use crate::shared::version::{LatestReleases, VersionSelector};
use dioxus::prelude::*;
use factorio_version::Version;
use std::collections::BTreeMap;
use crate::components::input::Input;

#[component]
pub fn NewInstance() -> Element {
    let releases = use_resource(fetch_releases);
    let releases = use_memo(move || {
        releases().and_then(Result::ok).and_then(|r| {
            let stable = format!("stable ({})", r.stable.headless);
            let experimental = format!("experimental ({})", r.experimental.headless);
            Some((stable, experimental))
        })
    });

    let versions = use_resource(get_factorio_versions);
    let versions = use_memo(move || {
        versions().and_then(Result::ok).map(|mut v| {
            v.sort();
            let mut groups: BTreeMap<(u16, u16), Vec<Version>> = BTreeMap::new();

            for version in v {
                groups
                    .entry((version.major(), version.minor()))
                    .or_default()
                    .push(version);
            }

            groups
        })
    });

    if let (Some(versions), Some((stable, experimental))) = (versions(), releases()) {
        let mut query = use_signal(String::new);
        let mut selected_version = use_signal(|| Some(VersionSelector::Stable));
        let mut name = use_signal(String::new);

        rsx! {
            div {
                form {
                    onsubmit: move |event: Event<FormData>| {
                        event.prevent_default();
                        info!("submit: {name:?} - {selected_version:?}");
                        // let t = match event.get_first("name").unwrap() {
                        //     FormValue::Text(t) => Ok(t),
                        //     FormValue::File(_) => Err("test".to_string()),
                        // }
                        //     .unwrap();
                        Ok(())
                    },
                    label {
                        "Name"
                        Input { name: "name", r#type: "text", placeholder: "Instance Name", value: name, oninput: move |e: FormEvent| name.set(e.value()) }
                    }
                    Combobox::<VersionSelector> {
                        query: Some(query()),
                        on_query_change: move |q| query.set(q),
                        value: Some(selected_version.into()),
                        on_value_change: move |v| selected_version.set(v),
                        placeholder: "Select a version",
                        aria_label: "Select a version",
                        list_aria_label: "Versions",
                        ComboboxEmpty { "No Version found." }
                        ComboboxOption::<VersionSelector> {
                            index: 0usize,
                            value: VersionSelector::Stable,
                            text_value: stable.clone(),
                            {stable}
                        }
                        ComboboxOption::<VersionSelector> {
                            index: 1usize,
                            value: VersionSelector::Experimental,
                            text_value: experimental.clone(),
                            {experimental}
                        }
                        for (i, value) in versions.iter().map(|(_, vec)| vec).flatten().enumerate() {
                            ComboboxOption::<VersionSelector> {
                                index: i + 2,
                                value: value.clone(),
                                text_value: value.to_string(),
                                {value.to_string()}
                            }
                        }
                    }
                    Input { name: "Create", r#type: "submit", value: "Create" }
                }
            }
        }
    } else {
        rsx! {
            div { "loading..." }
        }
    }
}

#[get("/api/factorio_versions", state: axum::Extension<crate::backend::AppState>)]
async fn get_factorio_versions() -> ServerFnResult<Vec<Version>> {
    use crate::backend::error::BackendError;

    let versions = state
        .manager
        .cache()
        .get_available_versions()
        .await
        .map_err(BackendError::from)?;

    Ok(versions.keys().map(|v| (*v).into()).collect())
}

#[get("/api/factorio_releases")]
async fn fetch_releases() -> ServerFnResult<LatestReleases> {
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
