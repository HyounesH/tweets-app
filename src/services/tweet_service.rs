use sqlx::PgPool;
use uuid::Uuid;
use crate::repositories::tweet_repository;
use crate::models::tweet::{CreateTweet, Tweet};

pub async fn get_all_tweets(pool: &PgPool) -> Result<Vec<Tweet>, sqlx::Error> {
    tweet_repository::get_all(pool).await
}

pub async fn get_feed(pool: &PgPool, user_id: Uuid) -> Result<Vec<Tweet>, sqlx::Error> {
    tweet_repository::get_feed(pool, user_id).await
}

pub async fn create_tweet(pool: &PgPool, author_id: Uuid, content: String) -> Result<Tweet, sqlx::Error> {
    let input = CreateTweet { author_id, content };
    tweet_repository::create(pool, input).await
}

pub async fn delete_tweet(pool: &PgPool, tweet_id: Uuid) -> Result<(), sqlx::Error> {
    tweet_repository::delete(pool, tweet_id).await.map(|_| ())
}