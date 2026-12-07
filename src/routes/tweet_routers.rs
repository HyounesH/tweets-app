use axum::{
    routing::{get, post},
    Router,
};

use sqlx::PgPool;

use crate::handlers::tweet_handler::{
    create_tweet_handler, delete_tweet_handler, get_all_tweets_handler, get_feed_handler,
};

pub fn tweet_routes()-> Router<PgPool> {
    Router::new()
        .route("/tweets", get(get_all_tweets_handler).post(create_tweet_handler))
        .route("/tweets/feed/{user_id}", get(get_feed_handler))
        .route("/tweets/{tweet_id}", post(delete_tweet_handler))
}