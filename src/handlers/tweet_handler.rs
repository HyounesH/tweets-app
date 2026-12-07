use axum::{
    extract::{State, Path},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;
use crate::services:: tweet_service;
use crate::models::tweet::{CreateTweet, Tweet};


pub async fn get_all_tweets_handler(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Tweet>>, StatusCode> {
    match tweet_service::get_all_tweets(&pool).await {
        Ok(tweets) => Ok(Json(tweets)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}


pub async fn get_feed_handler(
    State(pool): State<PgPool>,
    Path(user_id): Path<uuid::Uuid>,
) -> Result<Json<Vec<Tweet>>, StatusCode> {
    match tweet_service::get_feed(&pool, user_id).await {
        Ok(tweets) => Ok(Json(tweets)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}


pub async fn create_tweet_handler(
    State(pool): State<PgPool>,
    Json(input): Json<CreateTweet>,
) -> Result<(StatusCode, Json<Tweet>), StatusCode> {
    match tweet_service::create_tweet(&pool, input.author_id, input.content).await {
        Ok(tweet) => Ok((StatusCode::CREATED, Json(tweet))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn delete_tweet_handler(
    State(pool): State<PgPool>,
    Path(tweet_id): Path<uuid::Uuid>,
) -> Result<StatusCode, StatusCode> {
    match tweet_service::delete_tweet(&pool, tweet_id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}