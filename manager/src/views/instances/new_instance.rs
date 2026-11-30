use std::collections::BTreeMap;
use dioxus::prelude::*;
use factorio_version::Version;
use crate::components::combobox::*;

#[component]
pub fn NewInstance() -> Element {
    let versions = use_resource(get_factorio_versions);
    let versions = use_memo(move || {
        let t = versions().and_then(Result::ok).map(|mut v| {
            v.sort();
            let mut groups: BTreeMap<(u16, u16), Vec<Version>> = BTreeMap::new();

            for version in v {
                groups
                    .entry((version.major(), version.minor()))
                    .or_default()
                    .push(version);
            }

            groups
        });
        t
    });
    // TODO: this creates a copy might be worth it to already sort on the server!
    if let Some(versions) = versions() {
        let mut query = use_signal(String::new);

        rsx! {
            div {
                form {
                    onsubmit: move |event: Event<FormData>| {
                        event.prevent_default();
                        // tracing::info!("submit: {event:?} - {selected_version}");
                        // let t = match event.get_first("name").unwrap() {
                        //     FormValue::Text(t) => Ok(t),
                        //     FormValue::File(_) => Err("test".to_string()),
                        // }
                        //     .unwrap();
                        Ok(())
                    },
                    label {
                        "Name"
                        input { name: "name" }
                    }
                    Combobox::<Version> {
                        query: Some(query()),
                        on_query_change: move |q| query.set(q),
                        placeholder: "Select a version",
                        aria_label: "Select a version",
                        list_aria_label: "Versions",
                        ComboboxEmpty { "No Version found." },
                        ComboboxOption::<Version> {
                            index: 0usize,
                            value: [0,0,0],
                            text_value: "stable",
                            {"stable"}
                        }
                        ComboboxOption::<Version> {
                            index: 1usize,
                            value: [0,0,1],
                            text_value: "experimental",
                            {"experimental"}
                        }
                        for (i, value) in versions.iter().map(|(_, vec)| vec).flatten().enumerate() {
                            ComboboxOption::<Version> {
                                index: i+2,
                                value: value.clone(),
                                text_value: value.to_string(),
                                {value.to_string()}
                            }
                        }
                    }
                    input { name: "Create", r#type: "submit", value: "Create" }
                }
            }
        }
    } else {
        rsx! {
            div {
                "loading..."
            }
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
