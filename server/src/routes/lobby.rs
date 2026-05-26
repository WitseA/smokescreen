use actix::Addr;
use actix_web::{web, HttpResponse, Scope};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::db::lobby_repo;
use crate::error::{AppError, AppResult};
use crate::games::GameType;
use crate::lobby::code;
use crate::lobby::manager::{GetOrSpawn, LobbyManager};

pub fn scope() -> Scope {
    web::scope("/api/lobby")
        .route("", web::post().to(create_lobby))
        .route("/{code}", web::get().to(get_lobby))
}

#[derive(Deserialize)]
struct CreateLobbyBody {
    host_nickname: String,
    game_type: String,
}

#[derive(Serialize)]
struct CreateLobbyResponse {
    code: String,
}

async fn create_lobby(
    body: web::Json<CreateLobbyBody>,
    pool: web::Data<PgPool>,
    manager: web::Data<Addr<LobbyManager>>,
) -> AppResult<HttpResponse> {
    let nickname = body.host_nickname.trim();
    if nickname.is_empty() || nickname.len() > 24 {
        return Err(AppError::BadRequest(
            "nickname must be 1-24 characters".into(),
        ));
    }
    let game_type = GameType::parse(&body.game_type)
        .ok_or_else(|| AppError::BadRequest(format!("unknown game_type: {}", body.game_type)))?;

    let row = lobby_repo::create(pool.get_ref(), game_type, nickname).await?;

    let _ = manager
        .send(GetOrSpawn {
            lobby_id: row.id,
            code: row.code.clone(),
        })
        .await
        .map_err(|_| AppError::Internal)?;

    Ok(HttpResponse::Created().json(CreateLobbyResponse { code: row.code }))
}

#[derive(Serialize)]
struct LobbyDetail {
    code: String,
    game_type: String,
    host_nickname: String,
    status: String,
    max_players: i16,
    players: Vec<String>,
}

async fn get_lobby(
    path: web::Path<String>,
    pool: web::Data<PgPool>,
) -> AppResult<HttpResponse> {
    let raw = path.into_inner();
    let code = code::normalize(&raw);
    if !code::is_valid(&code) {
        return Err(AppError::BadRequest("invalid code format".into()));
    }
    let lobby = lobby_repo::find_by_code(pool.get_ref(), &code).await?;
    let players = lobby_repo::list_players(pool.get_ref(), lobby.id).await?;

    Ok(HttpResponse::Ok().json(LobbyDetail {
        code: lobby.code,
        game_type: lobby.game_type,
        host_nickname: lobby.host_nickname,
        status: lobby.status,
        max_players: lobby.max_players,
        players: players.into_iter().map(|p| p.nickname).collect(),
    }))
}
