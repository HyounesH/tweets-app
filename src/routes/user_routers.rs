use axum::{
    Router,
    routing::{get, post},
};

use sqlx::PgPool;

use crate::handlers::user_handler::{
    create_user_handler, get_all_users_handler, get_user_by_username_handler,
    get_user_tweets_handler,
};

pub fn user_routes() -> Router<PgPool> {
    Router::new()
        .route("/users", get(get_all_users_handler).post(create_user_handler))
        .route("/users/{username}", get(get_user_by_username_handler))
        .route("/users/{username}/tweets", get(get_user_tweets_handler))
}
