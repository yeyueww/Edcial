use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Deserialize, Serialize, ToSchema)]
pub struct CreatePost {
    pub text: String,
    pub tags: Option<Vec<String>>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct GetPosts {
    /// Fetch posts created before this time (UTC)
    pub time_before: Option<chrono::DateTime<chrono::Utc>>,
    /// Maximum number of posts to retrieve
    pub limit: Option<u8>,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct GetPopularPosts {
    pub limit: Option<u8>,
}