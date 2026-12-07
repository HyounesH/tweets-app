use axum::{
     extract::{State, Json},
     http::StatusCode,
 };
use sqlx::PgPool;
use crate::services::follower_service;
use crate::models::follower::ToggleFollow;

pub async fn toggle_follow_handler(
    State(pool): State<PgPool>,
    Json(input): Json<ToggleFollow>,
) -> Result<Json<bool>, StatusCode> {
    match follower_service::toggle_follow(&pool, input).await {
        Ok(result) => Ok(Json(result)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}