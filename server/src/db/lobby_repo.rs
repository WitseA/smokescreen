use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::games::GameType;
use crate::lobby::code;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct LobbyRow {
    pub id: Uuid,
    pub code: String,
    pub game_type: String,
    pub host_nickname: String,
    pub status: String,
    pub max_players: i16,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PlayerRow {
    pub nickname: String,
    pub joined_at: DateTime<Utc>,
}

pub async fn create(
    pool: &PgPool,
    game_type: GameType,
    host_nickname: &str,
) -> AppResult<LobbyRow> {
    for _ in 0..16 {
        let candidate = code::generate();
        let result: Result<LobbyRow, _> = sqlx::query_as(
            r#"
            INSERT INTO lobbies (code, game_type, host_nickname)
            VALUES ($1, $2, $3)
            RETURNING id, code, game_type, host_nickname, status, max_players, created_at
            "#,
        )
        .bind(&candidate)
        .bind(game_type.as_str())
        .bind(host_nickname)
        .fetch_one(pool)
        .await;

        match result {
            // Host is NOT pre-inserted into lobby_players — they join via WebSocket
            // like every other player, which keeps the roster table reflecting who's
            // currently connected.
            Ok(row) => return Ok(row),
            Err(sqlx::Error::Database(db_err)) if is_unique_violation(&*db_err) => continue,
            Err(e) => return Err(AppError::Db(e)),
        }
    }
    Err(AppError::Internal)
}

pub async fn find_by_code(pool: &PgPool, code: &str) -> AppResult<LobbyRow> {
    sqlx::query_as::<_, LobbyRow>(
        r#"
        SELECT id, code, game_type, host_nickname, status, max_players, created_at
        FROM lobbies WHERE code = $1
        "#,
    )
    .bind(code)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::LobbyNotFound)
}

pub async fn list_players(pool: &PgPool, lobby_id: Uuid) -> AppResult<Vec<PlayerRow>> {
    let rows = sqlx::query_as::<_, PlayerRow>(
        r#"SELECT nickname, joined_at FROM lobby_players WHERE lobby_id = $1 ORDER BY joined_at"#,
    )
    .bind(lobby_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn add_player(pool: &PgPool, lobby_id: Uuid, nickname: &str) -> AppResult<()> {
    let mut tx = pool.begin().await?;

    let max_players: Option<i16> =
        sqlx::query_scalar(r#"SELECT max_players FROM lobbies WHERE id = $1 FOR UPDATE"#)
            .bind(lobby_id)
            .fetch_optional(&mut *tx)
            .await?;
    let max_players = max_players.ok_or(AppError::LobbyNotFound)?;

    let count: i64 =
        sqlx::query_scalar(r#"SELECT COUNT(*) FROM lobby_players WHERE lobby_id = $1"#)
            .bind(lobby_id)
            .fetch_one(&mut *tx)
            .await?;

    if count >= max_players as i64 {
        return Err(AppError::LobbyFull);
    }

    let res = sqlx::query(
        r#"INSERT INTO lobby_players (lobby_id, nickname) VALUES ($1, $2)
           ON CONFLICT DO NOTHING"#,
    )
    .bind(lobby_id)
    .bind(nickname)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NicknameTaken);
    }

    tx.commit().await?;
    Ok(())
}

pub async fn remove_player(pool: &PgPool, lobby_id: Uuid, nickname: &str) -> AppResult<()> {
    sqlx::query(r#"DELETE FROM lobby_players WHERE lobby_id = $1 AND nickname = $2"#)
        .bind(lobby_id)
        .bind(nickname)
        .execute(pool)
        .await?;
    Ok(())
}

fn is_unique_violation(err: &dyn sqlx::error::DatabaseError) -> bool {
    err.code().as_deref() == Some("23505")
}
