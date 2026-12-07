use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ToggleFollow {
    pub follower_id: Uuid,
    pub following_id: Uuid,
}


#[derive(Debug, Serialize)]
pub struct FollowResult {
    pub is_following: bool,
}