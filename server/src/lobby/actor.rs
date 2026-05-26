use std::collections::HashMap;

use actix::prelude::*;
use serde::Serialize;
use uuid::Uuid;

/// Outbound message sent to a single connected WebSocket session.
#[derive(Message)]
#[rtype(result = "()")]
pub struct WsOutbound(pub String);

/// A WebSocket session subscribes to a lobby by sending this.
#[derive(Message)]
#[rtype(result = "u64")]
pub struct Connect {
    pub nickname: String,
    pub addr: Recipient<WsOutbound>,
}

/// Session disconnects (socket closed).
#[derive(Message)]
#[rtype(result = "()")]
pub struct Disconnect {
    pub session_id: u64,
}

/// Lobby actor: one per active lobby code. Tracks live WS sessions and
/// broadcasts roster changes. Game logic lives elsewhere — this actor
/// only owns connection state for now.
pub struct Lobby {
    pub lobby_id: Uuid,
    pub code: String,
    next_session_id: u64,
    sessions: HashMap<u64, Session>,
}

struct Session {
    nickname: String,
    addr: Recipient<WsOutbound>,
}

impl Lobby {
    pub fn new(lobby_id: Uuid, code: String) -> Self {
        Self {
            lobby_id,
            code,
            next_session_id: 1,
            sessions: HashMap::new(),
        }
    }

    fn roster(&self) -> Vec<&str> {
        // Deduplicate by nickname — one player may have one tab.
        let mut seen = std::collections::BTreeSet::new();
        for s in self.sessions.values() {
            seen.insert(s.nickname.as_str());
        }
        seen.into_iter().collect()
    }

    fn broadcast(&self, event: &OutboundEvent<'_>) {
        let payload = serde_json::to_string(event).unwrap_or_else(|_| "{}".to_string());
        for s in self.sessions.values() {
            let _ = s.addr.do_send(WsOutbound(payload.clone()));
        }
    }
}

impl Actor for Lobby {
    type Context = Context<Self>;
}

impl Handler<Connect> for Lobby {
    type Result = u64;

    fn handle(&mut self, msg: Connect, _: &mut Self::Context) -> Self::Result {
        let id = self.next_session_id;
        self.next_session_id += 1;
        self.sessions.insert(
            id,
            Session {
                nickname: msg.nickname.clone(),
                addr: msg.addr,
            },
        );
        self.broadcast(&OutboundEvent::Roster {
            players: self.roster(),
        });
        id
    }
}

impl Handler<Disconnect> for Lobby {
    type Result = ();

    fn handle(&mut self, msg: Disconnect, _: &mut Self::Context) {
        self.sessions.remove(&msg.session_id);
        self.broadcast(&OutboundEvent::Roster {
            players: self.roster(),
        });
    }
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum OutboundEvent<'a> {
    Roster { players: Vec<&'a str> },
}
