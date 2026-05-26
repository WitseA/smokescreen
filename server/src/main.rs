mod db;
mod error;
mod games;
mod lobby;
mod routes;

use std::{env, path::Path};

use actix::Actor;
use actix_files::{Files, NamedFile};
use actix_web::{web, App, HttpRequest, HttpServer, Result as ActixResult};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

use crate::lobby::manager::LobbyManager;

const DEFAULT_WEB_BUILD_DIR: &str = "../web/build";
const DEFAULT_PORT: u16 = 8000;

async fn spa_fallback(_req: HttpRequest) -> ActixResult<NamedFile> {
    let dir = env::var("WEB_BUILD_DIR").unwrap_or_else(|_| DEFAULT_WEB_BUILD_DIR.into());
    Ok(NamedFile::open(format!("{dir}/index.html"))?)
}

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    let database_url = env::var("DATABASE_URL")
        .map_err(|_| anyhow::anyhow!("DATABASE_URL not set (use a Neon connection string)"))?;
    let port: u16 = env::var("PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(DEFAULT_PORT);
    let bind = env::var("BIND").unwrap_or_else(|_| "0.0.0.0".into());
    let web_build_dir = env::var("WEB_BUILD_DIR").unwrap_or_else(|_| DEFAULT_WEB_BUILD_DIR.into());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let manager = LobbyManager::new().start();

    let serve_static = Path::new(&web_build_dir).is_dir();
    if !serve_static {
        tracing::warn!(
            web_build_dir = %web_build_dir,
            "web build not found — running API-only (use `npm run dev` for the frontend in development, or `npm run build` for production)",
        );
    }

    tracing::info!(%bind, port, serve_static, "smokescreen listening");

    HttpServer::new(move || {
        let mut app = App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(manager.clone()))
            .service(routes::lobby::scope())
            .service(routes::ws::scope());

        if serve_static {
            app = app.service(
                Files::new("/", web_build_dir.clone())
                    .index_file("index.html")
                    .default_handler(web::to(spa_fallback)),
            );
        }
        app
    })
    .bind((bind.as_str(), port))?
    .run()
    .await?;

    Ok(())
}
