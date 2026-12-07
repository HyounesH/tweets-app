use crate::models::user::{CreateUser, User};
use sqlx::PgPool;

pub async fn get_all_users(pool: &PgPool) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_as!(User, "SELECT * FROM users ORDER BY username")
        .fetch_all(pool)
        .await
}

pub async fn get_by_username(pool: &PgPool, username: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(User, "SELECT * FROM users WHERE username = $1", username)
        .fetch_optional(pool)
        .await
}

pub async fn create_user(pool: &PgPool, input: CreateUser) -> Result<User, sqlx::Error> {
    sqlx::query_as!(
        User,
        "INSERT INTO users (username, display_name) VALUES ($1, $2) RETURNING *",
        input.username,
        input.display_name
    )
    .fetch_one(pool)
    .await
}