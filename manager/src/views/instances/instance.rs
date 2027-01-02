use crate::shared::server_data::instance_id::InstanceId;
use crate::shared::server_data::ServerData;
use dioxus::prelude::*;

const INSTANCE_CSS: Asset = asset!("/assets/styling/instance.css");

#[component]
pub fn Instance(id: ReadSignal<InstanceId>) -> Element {
    let data: Store<ServerData> = use_context();

    rsx! {
        div { id: "instance",
            Stylesheet { href: INSTANCE_CSS }

            div { class: "sidebar",
                ul {
                    li { "Dashboard" }
                    li { "Mods" }
                    li { "Logs" }
                }
            }
            div { class: "content", "Content" }
        }
    }
}
