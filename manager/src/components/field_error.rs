use dioxus::prelude::*;

#[component]
pub fn FieldError(error: Option<String>) -> Element {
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
