use serde::{Deserialize, Serialize};
use time::PrimitiveDateTime;
use uuid::Uuid;



#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Tweet {
    pub id: Uuid,
    pub author_id: Uuid,
    pub content: String,
    pub created_at: PrimitiveDateTime,
    pub author_username: String,
    pub author_display_name: Option<String>,
    pub author_avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTweet {
    pub author_id: Uuid,
    pub content: String,
}