use crate::components::field_error::FieldError;
use crate::components::input::Input;
use crate::components::version_selector::VersionSelector;
use dioxus::prelude::*;
use factorio_version::VersionTarget;

#[derive(Clone, Default, PartialEq, Debug)]
struct FormErrors {
    name: Option<String>,
    version: Option<String>,
    general: Option<String>,
}

impl FormErrors {
    fn is_valid(&self) -> bool {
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
        general: None,
    }
}

#[component]
pub fn NewInstance() -> Element {
    let mut errors = use_signal(FormErrors::default);

    let selected_version = use_signal(|| Some(VersionTarget::Stable));
    let mut name = use_signal(String::new);

    let onsubmit = move |event: Event<FormData>| {
        event.prevent_default();

        async move {
            let validation = validate(&name(), selected_version());
            let valid = validation.is_valid();
            errors.set(validation);
            if !valid {
                return;
            }

            if let Err(err) = new_instance(name(), selected_version().unwrap()).await {
                errors.set(FormErrors {
                    name: None,
                    version: None,
                    general: Some(err.to_string()),
                });
            }
        }
    };

    rsx! {
        div {
            form { onsubmit,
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
                VersionSelector { selected_version }
                FieldError { error: errors().version }
                Input { name: "Create", r#type: "submit", value: "Create" }
                FieldError { error: errors().general }
            }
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
