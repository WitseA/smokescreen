use actix::{Actor, ActorContext, Addr, AsyncContext, Handler, Running, StreamHandler};
use actix_web::{web, HttpRequest, HttpResponse, Scope};
use actix_web_actors::ws;
use serde::Deserialize;
use sqlx::PgPool;

use crate::db::lobby_repo;
use crate::error::{AppError, AppResult};
use crate::lobby::actor::{Connect, Disconnect, Lobby, WsOutbound};
use crate::lobby::code;
use crate::lobby::manager::{GetOrSpawn, LobbyManager};

pub fn scope() -> Scope {
    web::scope("/ws").route("/{code}", web::get().to(ws_index))
}

#[derive(Deserialize)]
struct WsQuery {
    nickname: String,
}

async fn ws_index(
    req: HttpRequest,
    path: web::Path<String>,
    query: web::Query<WsQuery>,
    stream: web::Payload,
    pool: web::Data<PgPool>,
    manager: web::Data<Addr<LobbyManager>>,
) -> AppResult<HttpResponse> {
    let nickname = query.nickname.trim().to_string();
    if nickname.is_empty() || nickname.len() > 24 {
        return Err(AppError::BadRequest("invalid nickname".into()));
    }
    let normalized = code::normalize(&path.into_inner());
    if !code::is_valid(&normalized) {
        return Err(AppError::BadRequest("invalid code".into()));
    }

    let lobby_row = lobby_repo::find_by_code(pool.get_ref(), &normalized).await?;

    // Reserve a roster slot. NicknameTaken is tolerated here so a refresh /
    // racing reconnect doesn't kick the player out — proper session identity
    // (cookie-based seat) is on the roadmap.
    match lobby_repo::add_player(pool.get_ref(), lobby_row.id, &nickname).await {
        Ok(()) | Err(AppError::NicknameTaken) => {}
        Err(e) => return Err(e),
    }

    let lobby_addr = manager
        .send(GetOrSpawn {
            lobby_id: lobby_row.id,
            code: normalized.clone(),
        })
        .await
        .map_err(|_| AppError::Internal)?;

    let session = WsSession {
        session_id: 0,
        lobby_id: lobby_row.id,
        nickname,
        lobby: lobby_addr,
        pool: pool.get_ref().clone(),
    };

    ws::start(session, &req, stream).map_err(|_| AppError::Internal)
}

struct WsSession {
    session_id: u64,
    lobby_id: uuid::Uuid,
    nickname: String,
    lobby: Addr<Lobby>,
    pool: PgPool,
}

impl Actor for WsSession {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        let recipient = ctx.address().recipient();
        let nickname = self.nickname.clone();
        let lobby = self.lobby.clone();
        let addr = ctx.address();
        actix::spawn(async move {
            if let Ok(id) = lobby.send(Connect { nickname, addr: recipient }).await {
                addr.do_send(AssignSessionId(id));
            }
        });
    }

    fn stopping(&mut self, _: &mut Self::Context) -> Running {
        let lobby = self.lobby.clone();
        let id = self.session_id;
        let pool = self.pool.clone();
        let lobby_id = self.lobby_id;
        let nickname = self.nickname.clone();
        actix::spawn(async move {
            lobby.do_send(Disconnect { session_id: id });
            let _ = lobby_repo::remove_player(&pool, lobby_id, &nickname).await;
        });
        Running::Stop
    }
}

#[derive(actix::Message)]
#[rtype(result = "()")]
struct AssignSessionId(u64);

impl Handler<AssignSessionId> for WsSession {
    type Result = ();
    fn handle(&mut self, msg: AssignSessionId, _: &mut Self::Context) {
        self.session_id = msg.0;
    }
}

impl Handler<WsOutbound> for WsSession {
    type Result = ();
    fn handle(&mut self, msg: WsOutbound, ctx: &mut Self::Context) {
        ctx.text(msg.0);
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WsSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(b)) => ctx.pong(&b),
            Ok(ws::Message::Pong(_)) => {}
            Ok(ws::Message::Text(_)) => {
                // Game messages will be parsed here in a future pass.
            }
            Ok(ws::Message::Binary(_)) => {}
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            Ok(ws::Message::Continuation(_)) | Ok(ws::Message::Nop) => {}
            Err(_) => ctx.stop(),
        }
    }
}
