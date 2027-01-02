use crate::components::combobox::{Combobox, ComboboxEmpty, ComboboxOption};
use crate::components::field_error::FieldError;
use crate::shared::version::{fetch_releases, get_factorio_versions};
use dioxus::prelude::*;
use factorio_version::{Version, VersionTarget};
use std::collections::BTreeMap;

#[component]
pub fn VersionSelector(selected_version: Signal<Option<VersionTarget>>) -> Element {
    let releases = use_resource(fetch_releases);
    let releases = use_memo(move || {
        releases().and_then(Result::ok).map(|r| {
            let stable = format!("stable ({})", r.stable.headless);
            let experimental = format!("experimental ({})", r.experimental.headless);
            (stable, experimental)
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

        rsx! {
            Combobox::<VersionTarget> {
                query: Some(query()),
                on_query_change: move |q| query.set(q),
                value: Some(selected_version.into()),
                on_value_change: move |v| {
                    selected_version.set(v);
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
            FieldError {}
        }
    } else {
        rsx! { "Loading" }
    }
}
