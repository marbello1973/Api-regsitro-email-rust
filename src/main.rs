mod argon;
mod config;
mod db_conexion;
mod entidades;
mod errors;
mod handler;
mod jwt;
mod middleware;
mod repository;
mod rutas;
mod services;
mod validators;

use std::env;
use tracing::{error, info};

use crate::config::server_config::{ServerAddress, ServerConfig};
use crate::db_conexion::{pool::connection_pool, pool_state::AppState};
use crate::jwt::jwt::JwtService;
use crate::rutas::rutas::routes;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // Configuracion del servido<D-s><D-s>
    let config = ServerConfig::from_env();

    // 2. Conexión a base de datos
    let db_pool = match connection_pool(None).await {
        Ok(pool) => {
            info!("Database connection successfully...");
            pool
        }
        Err(e) => {
            error!("Error connecting to database: {}", e);
            std::process::exit(1);
        }
    };

    let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| "secret".to_string());
    let jwt_service = JwtService::new(jwt_secret);

    // configuracion del consumer
    let app_state = AppState {
        db: db_pool,
        jwt_service,
    };

    // configuracion de las rutas
    let app = routes(app_state);

    // 5. Iniciar servidor
    let listener = tokio::net::TcpListener::bind(&config.address())
        .await
        .unwrap();
    info!("Serveres connection successfully {}", config.url());

    axum::serve(listener, app).await.unwrap();
}
