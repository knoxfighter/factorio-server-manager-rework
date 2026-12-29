use crate::shared::server_data::{ServerData, ServerDataStoreExt, ServerInstanceStoreExt};
use crate::Route;
use dioxus::prelude::*;

const INSTANCES_CSS: Asset = asset!("/assets/styling/instances.css");

#[component]
pub fn Sidebar() -> Element {
    let data: Store<ServerData> = use_context();
    let instances = data.instances();

    rsx! {
        document::Link { rel: "stylesheet", href: INSTANCES_CSS }

        div { id: "instances",
            div { class: "list",
                ul {
                    for instance in instances.iter() {
                        li { "{instance.name()}" }
                    }
                }
            }

            div { class: "controls",
                ul {
                    li {
                        Link { to: Route::NewInstance {}, "New Instance" }
                    }
                    li { "Settings" }
                }
            }
        }
    }
}
