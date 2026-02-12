use sqlx::PgPool;

use crate::jwt::jwt::JwtService;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: PgPool,
    pub jwt_service: JwtService,
}

// impl AppState {
//     pub fn conn(db_pool: PgPool) -> Self {
//         Self { db: db_pool }
//     }
// }
