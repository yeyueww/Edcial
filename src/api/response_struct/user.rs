use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::db::user;

#[derive(Deserialize, Serialize, ToSchema)]
pub struct UserPubInfoResponse {
    pub pid: String,
    pub username: String,
    pub created_at: String,
    pub bio: Option<String>,
}

impl From<user::Model> for UserPubInfoResponse {
    fn from(user: user::Model) -> Self {
        UserPubInfoResponse {
            pid: user.pid,
            username: user.name,
            created_at: user.created_at.to_string(),
            bio: user.bio,
        }
    }
}
