use crate::db::{heart, post, user};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, Serialize, Clone, Debug, ToSchema)]
pub struct PostResponse {
    /// User ID of the post author
    pub user_pid: String,
    /// Username of the post author
    pub user_name: String,
    /// Timestamp when the post was created
    pub post_at: String,
    /// Number of hearts the post has received
    pub heart: i64,
    /// Tags associated with the post
    pub tags: Vec<String>,
    /// Content of the post
    pub text: String,
    /// Unique identifier for the post
    pub post_id: u64,
}

impl From<(post::Model, Option<user::Model>)> for PostResponse {
    fn from(model: (post::Model, Option<user::Model>)) -> Self {
        let user_name = if let Some(user) = model.1 {
            user.name
        } else {
            "Unknown".to_string()
        };

        PostResponse {
            user_pid: model.0.user_pid,
            user_name,
            post_at: model.0.post_at.to_string(),
            heart: model.0.heart,
            tags: model.0.tags,
            text: model.0.text,
            post_id: model.0.id as u64,
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, ToSchema)]
pub struct GetLikedPostsResponse {
    liked_posts: Option<u64>,
}

impl From<heart::Model> for GetLikedPostsResponse {
    fn from(model: heart::Model) -> Self {
        GetLikedPostsResponse {
            liked_posts: Some(model.post_id as u64),
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, ToSchema)]
pub struct GetLikedCommentsResponse {
    liked_comments: Option<u64>,
}

impl From<heart::Model> for GetLikedCommentsResponse {
    fn from(model: heart::Model) -> Self {
        GetLikedCommentsResponse {
            liked_comments: Some(model.comment_id as u64),
        }
    }
}
