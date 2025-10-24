use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize, Serialize, ToSchema)]
pub struct CreateUserRequest {
    #[schema(example = "user123")]
    pub username: String,
    #[schema(example = "user123@test.com")]
    pub email: String,
    #[schema(example = "7deac5c5a31e2b2ea32330bd3b47008a08050f56041a68f12dc9a3c6aec87ed0")]
    /// The password should be encrypted by sha256 on the client side before sending
    pub password: String,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct LoginRequest {
    #[schema(example = "user123@test.com")]
    pub email: String,
    #[schema(example = "7deac5c5a31e2b2ea32330bd3b47008a08050f56041a68f12dc9a3c6aec87ed0")]
    /// The password should be encrypted by sha256 on the client side before sending
    pub password: String,
}

#[derive(Deserialize, Serialize, ToSchema)]
pub struct GetPersonalPosts {
    pub user_pid: String,
    pub time_before: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: Option<u32>,
}
