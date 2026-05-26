use std::collections::HashMap;

use actix::prelude::*;
use uuid::Uuid;

use super::actor::Lobby;

/// Process-wide registry of live lobbies, keyed by code.
#[derive(Default)]
pub struct LobbyManager {
    lobbies: HashMap<String, Addr<Lobby>>,
}

impl LobbyManager {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Actor for LobbyManager {
    type Context = Context<Self>;
}

#[derive(Message)]
#[rtype(result = "Addr<Lobby>")]
pub struct GetOrSpawn {
    pub lobby_id: Uuid,
    pub code: String,
}

impl Handler<GetOrSpawn> for LobbyManager {
    type Result = MessageResult<GetOrSpawn>;

    fn handle(&mut self, msg: GetOrSpawn, _: &mut Self::Context) -> Self::Result {
        let entry = self
            .lobbies
            .entry(msg.code.clone())
            .or_insert_with(|| Lobby::new(msg.lobby_id, msg.code.clone()).start());
        MessageResult(entry.clone())
    }
}

#[derive(Message)]
#[rtype(result = "Option<Addr<Lobby>>")]
pub struct Get(pub String);

impl Handler<Get> for LobbyManager {
    type Result = MessageResult<Get>;

    fn handle(&mut self, msg: Get, _: &mut Self::Context) -> Self::Result {
        MessageResult(self.lobbies.get(&msg.0).cloned())
    }
}
