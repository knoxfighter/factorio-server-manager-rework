use crate::components::header::Header;
use crate::components::sidebar::Sidebar;
use crate::Route;
use dioxus::prelude::*;
use crate::shared::server_data::use_server_sync;

#[component]
pub fn MainLayout() -> Element {
    let nav = navigator();
    let login = use_server_future(check_login)?;

    use_effect(move || {
        if !matches!(login(), Some(Ok(()))) {
            nav.replace(Route::Login {});
        }
    });

    rsx! {
        if matches!(login(), Some(Ok(()))) {
            ServerDataProvider {
                Header {}
                Sidebar {}
                Outlet::<Route> {}
            }
        }
    }
}

#[component]
pub fn ServerDataProvider(children: Element) -> Element {
    use_server_sync();

    rsx! {
        {children}
    }
}

#[get("/api/check_login", _user: crate::backend::models::users::User)]
pub async fn check_login() -> ServerFnResult {
    Ok(())
}
