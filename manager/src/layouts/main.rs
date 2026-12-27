use crate::components::header::Header;
use crate::components::sidebar::Sidebar;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn MainLayout() -> Element {
    let nav = navigator();
    let login = use_server_future(check_login)?;

    use_effect(move || {
        if matches!(*login.read(), Some(Ok(()))) {
            nav.replace(Route::Login {});
        }
    });

    let logged_in = matches!(*login.read(), Some(Ok(())));

    rsx! {
        if logged_in {
            Header {}

            Sidebar {}

            Outlet::<Route> {}
        }
    }
}

#[get("/api/check_login", _user: crate::backend::models::users::User)]
pub async fn check_login() -> ServerFnResult {
    Ok(())
}
