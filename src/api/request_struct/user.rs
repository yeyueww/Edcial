use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Deserialize,Serialize,ToSchema)]
pub struct CreateUserRequest {
    #[schema(example = "user123")]
    pub username: String,
    #[schema(example = "user123@test.com")]
    pub email: String,
    #[schema(example = "strongPassword")]
    pub password: String,
}