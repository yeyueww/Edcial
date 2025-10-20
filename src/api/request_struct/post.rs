use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Deserialize, Serialize, ToSchema)]
pub struct CreatePost {
    pub user_id: i32,
    pub text: String,
    pub tags: Option<Vec<String>>,
}

#[derive(Deserialize, Serialize, IntoParams, ToSchema)]
pub struct GetPosts {
    /// Fetch posts created before this time (UTC)
    pub time_before: Option<chrono::DateTime<chrono::Utc>>,
    /// Maximum number of posts to retrieve
    pub limit: Option<u8>,
}

#[derive(Deserialize, Serialize, IntoParams, ToSchema)]
pub struct GetPopularPosts {
    pub offset: Option<u32>,
    pub limit: Option<u8>,
}