use sqlx::PgPool;
use crate::models::user::{CreateUser, User};
use crate::models::tweet::Tweet;
use crate::repositories::tweet_repository;
use crate::repositories::user_repository;

pub async fn get_all_users(pool: &PgPool) -> Result<Vec<User>, sqlx::Error> {
    user_repository::get_all_users(pool).await
}

pub async fn get_user_by_username(pool: &PgPool, username: &str) -> Result<Option<User>, sqlx::Error> {
    user_repository::get_by_username(pool, username).await
}

pub async fn create_user(pool: &PgPool, input: CreateUser) -> Result<User, sqlx::Error> {
    user_repository::create_user(pool, input).await
}

pub async fn get_user_tweets(pool: &PgPool, username: &str) -> Result<Vec<Tweet>, sqlx::Error> {
    tweet_repository::get_by_username(pool, username).await
}