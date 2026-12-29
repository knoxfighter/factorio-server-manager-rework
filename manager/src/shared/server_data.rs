#[cfg(feature = "server")]
mod instance;
mod instance_id;

use dioxus::prelude::*;
use dioxus_fullstack::ServerEvents;
use factorio_version::VersionTarget;
use serde::{Deserialize, Serialize};
use crate::shared::server_data::instance_id::InstanceId;

#[derive(Serialize, Deserialize, Debug, Clone, Store)]
pub struct ServerData {
    instances: Vec<ServerInstance>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Store)]
pub struct ServerInstance {
    id: InstanceId,
    name: String,
    factorio_version: VersionTarget,
}

// Conversion/Copy from the Database model.
#[cfg(feature = "server")]
impl From<instance::Instance> for ServerInstance {
    fn from(value: instance::Instance) -> Self {
        Self {
            id: value.id,
            name: value.name,
            factorio_version: value.factorio_version,
        }
    }
}

// The message sent over the wire.
#[derive(Serialize, Deserialize, Debug, Clone)]
enum Msg {
    SnapShot(ServerData),
    AddInstance(ServerInstance),
    RemoveInstance(InstanceId),
}

impl ServerData {
    fn new() -> Self {
        Self {
            instances: Vec::new(),
        }
    }
}

#[cfg(feature = "server")]
impl ServerData {
    async fn init(
        pool: &crate::backend::DbPool,
    ) -> Result<Self, crate::backend::error::BackendError> {
        use instance::Instance;
        let all = Instance::get_all(pool).await?;

        Ok(Self {
            instances: all.into_iter().map(Instance::into).collect(),
        })
    }

    async fn send_update(msg: Msg) {
        // will fail with no listener, which we don't care about
        let _ = data::UPDATES.send(msg);
    }

    pub async fn add_instance(
        &mut self,
        db: &crate::backend::DbPool,
        name: impl AsRef<str>,
        version: VersionTarget,
    ) -> Result<(), crate::backend::error::BackendError> {
        // insert into DB
        let inst: ServerInstance = instance::Instance::create(db, name, version).await?.into();

        // save in self
        self.instances.push(inst.clone());

        // Send the update to all clients
        Self::send_update(Msg::AddInstance(inst)).await;

        Ok(())
    }

    pub async fn remove_instance(&mut self, db: &crate::backend::DbPool, id: InstanceId) -> Result<(), crate::backend::error::BackendError> {
        // delete from DB
        instance::Instance::delete(db, id).await?;;

        // save in self
        self.instances.retain(|inst| inst.id != id);

        // send update to clients
        Self::send_update(Msg::RemoveInstance(id)).await;

        Ok(())
    }
}

// Client side extension of the Store, so we trigger component refreshes on update.
#[store]
impl<Lens> Store<ServerData, Lens> {
    fn server_event(&mut self, msg: Msg) {
        match msg {
            Msg::SnapShot(snapshot) => {
                self.instances().set(snapshot.instances);
            }
            Msg::AddInstance(inst) => {
                self.instances().push(inst);
            }
            Msg::RemoveInstance(id) => {
                self.instances().retain(|inst| inst.id != id);
            }
        }
    }
}

// Source Data the server works on.
#[cfg(feature = "server")]
pub mod data {
    use super::*;
    use crate::backend::error::BackendError;
    use crate::backend::DbPool;
    use std::sync::{LazyLock, OnceLock};
    use tokio::sync::{broadcast, Mutex, MutexGuard};

    static SERVER_DATA: OnceLock<Mutex<ServerData>> = OnceLock::new();
    pub(super) static UPDATES: LazyLock<broadcast::Sender<Msg>> =
        LazyLock::new(|| broadcast::Sender::new(64));

    pub async fn init(pool: &DbPool) -> Result<(), BackendError> {
        // we ignore if DATA was already set, this function should only be called on init.
        let _ = SERVER_DATA.set(Mutex::new(ServerData::init(pool).await?));
        Ok(())
    }

    pub async fn get_locked() -> MutexGuard<'static, ServerData> {
        SERVER_DATA.get().unwrap().lock().await
    }
}

// Subscribe to all update events
#[get("/api/data", _user: crate::backend::models::users::User)]
async fn data_sync() -> ServerFnResult<ServerEvents<Msg>> {
    Ok(ServerEvents::new(|mut tx| async move {
        // copy the data under lock, also subscribe under lock
        let (mut updates, data) = {
            let d = data::get_locked().await;
            (data::UPDATES.subscribe(), d.clone())
        };

        if tx.send(Msg::SnapShot(data)).await.is_err() {
            return;
        }

        // loop for all updates that happen to the data
        while let Ok(msg) = updates.recv().await {
            if tx.send(msg).await.is_err() {
                break;
            }
        }
    }))
}

// Client Side setup
pub fn use_server_sync() {
    let store = use_store(ServerData::new);
    let mut data = use_context_provider(move || store);

    use_future(move || async move {
        // reconnection loop
        loop {
            if let Ok(mut stream) = data_sync().await {
                while let Some(Ok(msg)) = stream.recv().await {
                    debug!("Received server event: {msg:?}");
                    data.server_event(msg);
                }
            }
            // If disconnected, wait before trying to reconnect
            dioxus_sdk_time::sleep(std::time::Duration::from_secs(5)).await;
        }
    });
}
