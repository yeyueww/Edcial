use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Deserialize, Serialize, ToSchema)]
pub struct CreatePost {
    pub text: String,
    pub tags: Option<Vec<String>>,
}

#[derive(Deserialize, Serialize, ToSchema, IntoParams)]
pub struct GetPosts {
    /// Fetch posts created before this time (UTC)
    pub time_before: Option<chrono::DateTime<chrono::Utc>>,
    /// Maximum number of posts to retrieve: Default is 30
    pub limit: Option<u8>,
}

#[derive(Deserialize, Serialize, ToSchema, IntoParams)]
pub struct GetPersonalPosts {
    pub user_pid: String,
    pub time_before: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: Option<u32>,
}

#[derive(Deserialize, Serialize, ToSchema, IntoParams)]
pub struct GetLikedPosts {
    pub post_ids: Vec<i32>,
}

#[derive(Deserialize, Serialize, ToSchema, IntoParams)]
pub struct GetLikedComments {
    pub comment_ids: Vec<i32>,
}
