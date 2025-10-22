use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::db::{heart, post, user};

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
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, ToSchema)]
pub struct GetLikeForPersonResponse {
    liked_posts: Option<u64>,
    liked_comments: Option<u64>,
}

impl From<heart::Model> for GetLikeForPersonResponse {
    fn from(model: heart::Model) -> Self {
        GetLikeForPersonResponse {
            liked_posts: match model.post_id {
                1.. => {Some(model.post_id as u64)}
                _ => None,
            },
            liked_comments: match model.comment_id {
                1.. => {Some(model.comment_id as u64)}
                _ => None,
            },
        }
    }
}