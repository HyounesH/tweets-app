use axum::{
    extract::{State, Path},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;
use crate::services:: user_service;
use crate::models::user::{CreateUser, User};
use crate::models::tweet::Tweet;

pub async fn get_all_users_handler(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<User>>, StatusCode> {
    match user_service::get_all_users(&pool).await {
        Ok(users) => Ok(Json(users)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_user_by_username_handler(
    State(pool): State<PgPool>,
    Path(username): Path<String>,
) -> Result<Json<User>, StatusCode> {
    match user_service::get_user_by_username(&pool, &username).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn create_user_handler(
    State(pool): State<PgPool>,
    Json(input): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), StatusCode> {
    match user_service::create_user(&pool, input).await {
        Ok(user) => Ok((StatusCode::CREATED, Json(user))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn get_user_tweets_handler(
    State(pool): State<PgPool>,
    Path(username): Path<String>,
) -> Result<Json<Vec<Tweet>>, StatusCode> {
    match user_service::get_user_tweets(&pool, &username).await {
        Ok(tweets) => Ok(Json(tweets)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
