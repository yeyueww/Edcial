use actix_web::{post, web, HttpResponse, Responder};
use actix_web::cookie::{Cookie, time::Duration};
use log::{error, info};
use sea_orm::{ActiveModelTrait, EntityTrait, Set, QueryFilter, QuerySelect};
use sea_orm::prelude::*;

use crate::{
    AppState,
    api::request_struct::CreateUserRequest,
};
use crate::api::request_struct::LoginRequest;
use crate::db::{user};

#[utoipa::path(
    tag = "User",
    responses(
        (status = 200, description = "User created"),
        (status = 409, description = "Email already in use"),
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
            return HttpResponse::Conflict().finish();
        }
        Ok(None) => {}
        Err(e) => {
            error!("email check failed: {}", e);
            return HttpResponse::InternalServerError().finish();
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
            HttpResponse::Ok().finish()
        },
        Err(e) => {
            error!("{}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "User",
    responses(
        (status = 200, description = "Login successful"),
        (status = 401, description = "Invalid email or password"),
        (status = 500, description = "Internal Server Error")
    )
)]
#[post("/login")]
pub async fn login(
    app_state: web::Data<AppState>,
    query: web::Json<LoginRequest>,
) -> impl Responder {
    match user::Entity::find()
        .columns([user::Column::Email, user::Column::Password])
        .filter(user::Column::Email.eq(query.email.clone()))
        .filter(user::Column::Password.eq(query.password.clone()))
        .one(&app_state.db_conn)
        .await {
        Ok(Some(user)) => {
            HttpResponse::Ok()
                .cookie(
                    Cookie::build("Session", user.pid.to_string())
                        .path("/")
                        .http_only(true)
                        .max_age(Duration::days(1))
                        .finish()
                )
                .finish()
        }
        Ok(None) => {
            HttpResponse::Unauthorized().finish()
        }
        Err(e) => {
            error!("{}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

// pub async fn update_session(
//     req: HttpRequest,
// ) -> impl Responder {
//     if let Some(cookie) = req.cookie("Session") {
//         if cookie.value() == "true" {
//             return HttpResponse::Ok().body("Session is valid");
//         }
//     }
//     HttpResponse::Unauthorized().body("Invalid session")
// }
