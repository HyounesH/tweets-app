use axum:: {
    routing::post,
    Router,
};

use sqlx::PgPool;

use crate::handlers::follower_handler::toggle_follow_handler;

pub fn follower_routes() -> Router<PgPool> {
    Router::new().route("/follows", post(toggle_follow_handler))
}