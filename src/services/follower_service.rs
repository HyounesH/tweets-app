use crate::repositories::follower_repository;
use crate::models::follower::ToggleFollow;
use sqlx::PgPool;

pub async fn toggle_follow(pool: &sqlx::PgPool, input: ToggleFollow) -> Result<bool, sqlx::Error> {
    follower_repository::toggle_follow(pool, input).await
}