use actix_web::{post, web, HttpResponse, Responder};
use log::{error, info};
use sha2::{Digest, Sha256};
use sea_orm::{ActiveModelTrait, EntityTrait, Set, QueryFilter};
use sea_orm::prelude::*;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{AppState};
use crate::db::{user};

#[derive(Deserialize,Serialize,ToSchema)]
pub struct CreateUserRequest {
    #[schema(example = "user123")]
    pub username: String,
    #[schema(example = "user123@test.com")]
    pub email: String,
    #[schema(example = "strongPassword")]
    pub password: String,
}

#[utoipa::path(
    responses(
        (status = 200, description = "User created"),
        (status = 500, description = "Internal Server Error")
    )
)]
#[post("/new_user")]
pub async fn create_user(
    request: web::Json<CreateUserRequest>,
    app_state: web::Data<AppState>
) -> impl Responder {
    match user::Entity::find()
        .filter(user::Column::Email.eq(request.email.clone()))
        .one(&app_state.db_conn)
        .await
    {
        Ok(Some(_)) => {
            return HttpResponse::Conflict().body("Email already in use");
        }
        Ok(None) => {}
        Err(e) => {
            error!("email check failed: {}", e);
            return HttpResponse::InternalServerError().body("Internal Server Error");
        }
    }

    let mut sha256_hasher = Sha256::new();
   sha256_hasher.update(&request.password.as_bytes());
    let password_hash = hex::encode(sha256_hasher.finalize());

    let new_user = user::ActiveModel {
        name: Set(request.username.clone()),
        email: Set(request.email.clone()),
        password_hash: Set(password_hash),
        created_at: Set(DateTimeWithTimeZone::from(chrono::Utc::now())),
        ..Default::default()
    };

    match new_user.insert(&app_state.db_conn).await {
        Ok(s) => {
            info!("{:?}",s);
            HttpResponse::Ok().body("User created")
        },
        Err(e) => {
            error!("{}", e);
            HttpResponse::InternalServerError().body("Internal Server Error")
        }
    }
}

pub async fn get_user_info() {

}