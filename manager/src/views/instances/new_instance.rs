use crate::components::combobox::*;
use crate::components::input::Input;
use crate::shared::version::{fetch_releases, get_factorio_versions};
use dioxus::prelude::*;
use factorio_version::{Version, VersionTarget};
use std::collections::BTreeMap;

#[derive(Clone, Default, PartialEq, Debug)]
struct FormErrors {
    name: Option<String>,
    version: Option<String>,
}

impl FormErrors {
    fn is_empty(&self) -> bool {
        self.name.is_none() && self.version.is_none()
    }
}

fn validate(name: &str, version: Option<VersionTarget>) -> FormErrors {
    FormErrors {
        name: name
            .trim()
            .is_empty()
            .then(|| "Name is required.".to_string()),
        version: version
            .is_none()
            .then(|| "Please select a version.".to_string()),
    }
}

#[component]
fn FieldError(error: Option<String>) -> Element {
    rsx! {
        if let Some(error) = error {
            div {
                role: "alert",
                style: "color: var(--secondary-error-color); font-size: 0.875rem;",
                "{error}"
            }
        }
    }
}

#[component]
pub fn NewInstance() -> Element {
    let mut errors = use_signal(FormErrors::default);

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
        let mut selected_version = use_signal(|| Some(VersionTarget::Stable));
        let mut name = use_signal(String::new);

        let onsubmit = move |event: Event<FormData>| {
            event.prevent_default();

            async move {
                let validation = validate(&name(), selected_version());
                let valid = validation.is_empty();
                errors.set(validation);
                if !valid {
                    return;
                }

                if let Err(err) = new_instance(name(), selected_version().unwrap()).await {
                    errors.set(FormErrors {
                        name: Some(err.to_string()),
                        version: None,
                    });
                }
            }
        };

        rsx! {
            div {
                form {
                    onsubmit,
                    label {
                        "Name"
                        Input {
                            name: "name",
                            r#type: "text",
                            placeholder: "Instance Name",
                            value: name,
                            aria_invalid: errors().name.is_some(),
                            oninput: move |e: FormEvent| {
                                name.set(e.value());
                                errors.write().name = None;
                            },
                        }
                    }
                    FieldError { error: errors().name }
                    Combobox::<VersionTarget> {
                        query: Some(query()),
                        on_query_change: move |q| query.set(q),
                        value: Some(selected_version.into()),
                        on_value_change: move |v| {
                            selected_version.set(v);
                            errors.write().version = None;
                        },
                        placeholder: "Select a version",
                        aria_label: "Select a version",
                        list_aria_label: "Versions",
                        ComboboxEmpty { "No Version found." }
                        ComboboxOption::<VersionTarget> {
                            index: 0usize,
                            value: VersionTarget::Stable,
                            text_value: stable.clone(),
                            {stable}
                        }
                        ComboboxOption::<VersionTarget> {
                            index: 1usize,
                            value: VersionTarget::Experimental,
                            text_value: experimental.clone(),
                            {experimental}
                        }
                        for (i, value) in versions.iter().map(|(_, vec)| vec).flatten().enumerate() {
                            ComboboxOption::<VersionTarget> {
                                index: i + 2,
                                value: value.clone(),
                                text_value: value.to_string(),
                                {value.to_string()}
                            }
                        }
                    }
                    FieldError { error: errors().version }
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

#[post("/api/instances/new", _user: crate::backend::models::users::User, state: axum::Extension<crate::backend::AppState>)]
pub async fn new_instance(name: String, version: VersionTarget) -> ServerFnResult {
    use crate::backend::error::BackendError;
    use crate::backend::AppState;
    use axum::Extension;
    use factorio_server::manager::Manager;

    // validate user input
    // version is already validated by parsing it from a string (see factorio-version)

    // name
    let name = name.trim();
    let state: &Extension<AppState> = &state;
    Manager::validate_filename(name)
        .await
        .map_err(BackendError::from)?;

    crate::shared::server_data::data::get_locked()
        .await
        .add_instance(&state.db, name, version)
        .await?;

    Ok(())
}
