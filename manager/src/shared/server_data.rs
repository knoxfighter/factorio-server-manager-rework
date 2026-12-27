use dioxus::prelude::*;
use dioxus_fullstack::ServerEvents;
use serde::{Deserialize, Serialize};
use factorio_version::VersionTarget;

#[derive(Serialize, Deserialize, Debug, Default, Store)]
struct ServerData {
    instances: Vec<ServerInstance>,
}

#[derive(Serialize, Deserialize, Debug, Store)]
struct ServerInstance {
    id: i32,
    name: String,
    version: VersionTarget,
}

#[derive(Serialize, Deserialize)]
enum Msg {
    SnapShot(ServerData),
}

// TODO: On ServerSide, add impl that sends changes to client automatically
// TODO: On ClientSide, add impl that updates based on the sent Msg. UI updates are done by the dioxus Store.
// Example: https://claude.ai/chat/7b4ad61e-c54d-3a46-9b46-7fa777264a66

#[get("/api/data", _user: crate::backend::models::users::User)]
async fn data_sync() -> ServerFnResult<ServerEvents<Msg>> {
    Ok(ServerEvents::new(|mut tx| async move {

    }))
}

pub fn use_server_sync() {
    let store = use_store(ServerData::default);
    let mut data = use_context_provider(move || store);

    use_future(move || async move {
        loop { // reconnection loop
            if let Ok(mut stream) = data_sync().await {
                while let Some(Ok(stream)) = stream.recv().await {
                    // TODO: Update the client side struct
                }
            }
            // If disconnected, wait before trying to reconnect
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    });
}
