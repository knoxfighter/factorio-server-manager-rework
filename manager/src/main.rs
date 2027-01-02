use crate::components::echo::Echo;
use crate::components::toast::ToastProvider;
use crate::shared::server_data::instance_id::InstanceId;
use crate::views::instances::instance::Instance;
use crate::views::instances::new_instance::NewInstance;
use crate::views::login::Login;
use dioxus::prelude::*;
use layouts::main::MainLayout;
use layouts::root::RootLayout;

#[cfg(feature = "server")]
mod backend;
mod components;
mod layouts;
pub mod password;
pub(crate) mod shared;
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(RootLayout)]
        #[route("/login")]
        Login {},

        #[layout(MainLayout)]
            #[route("/")]
            Echo {},

            #[route("/instances/new")]
             NewInstance {},

            #[route("/instance/:id")]
            Instance { id: InstanceId},
        // #[end_layout]
    // #[end_layout]
}

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(App);
}

#[cfg(feature = "server")]
#[tokio::main]
async fn main() {
    backend::launch().await;
}

#[component]
fn App() -> Element {
    rsx! {
        ToastProvider { Router::<Route> {} }
    }
}
