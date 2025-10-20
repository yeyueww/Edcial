use actix_web::{post, web, HttpResponse, Responder};
use log::{error, info};
use sea_orm::{ActiveModelTrait, EntityTrait, Set, QueryFilter};
use sea_orm::prelude::*;

use crate::{
    AppState,
    api::request_struct::CreateUserRequest,
};
use crate::db::{user};


#[utoipa::path(
    tag = "Users",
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

    let new_user = user::ActiveModel {
        pid: Set(format!("did:edcial_main:{}",Uuid::now_v7().to_string())),
        name: Set(request.username.clone()),
        email: Set(request.email.clone()),
        password: Set(request.password.clone()),
        created_at: Set(DateTimeWithTimeZone::from(chrono::Utc::now())),
        ..Default::default()
    };

    match new_user.insert(&app_state.db_conn).await {
        Ok(s) => {
            info!("{:?}",s);
            HttpResponse::Ok().body(format!("User created: {:?}", s))
        },
        Err(e) => {
            error!("{}", e);
            HttpResponse::InternalServerError().body("Internal Server Error")
        }
    }
}

pub async fn get_user_info() -> impl Responder{
    HttpResponse::Ok().body("User info")
}
