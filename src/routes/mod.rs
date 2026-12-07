pub mod user_routers;
pub mod tweet_routers;
pub mod follower_routers;

use axum::Router;
use sqlx::PgPool;

pub fn routes() -> Router<PgPool> {
    Router::new()
        .merge(user_routers::user_routes())
        .merge(tweet_routers::tweet_routes())
        .merge(follower_routers::follower_routes())
}