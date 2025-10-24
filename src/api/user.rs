use actix_web::cookie::Cookie;
use actix_web::web::service;
use actix_web::{HttpResponse, Responder, get, post, web};
use log::{error, info};
use sea_orm::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, QuerySelect, Set};

use crate::account::UserAccount;
use crate::api::request_struct::LoginRequest;
use crate::db::user;
use crate::{
    AppState, api::request_struct::CreateUserRequest, api::response_struct::UserPubInfoResponse,
};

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
    app_state: web::Data<AppState>,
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
        pid: Set(format!("did:edcial_main:{}", Uuid::now_v7().to_string())),
        name: Set(request.username.clone()),
        email: Set(request.email.clone()),
        password: Set(request.password.clone()),
        created_at: Set(DateTimeWithTimeZone::from(chrono::Utc::now())),
        ..Default::default()
    };

    match new_user.insert(&app_state.db_conn).await {
        Ok(_) => HttpResponse::Ok().finish(),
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
        .columns([
            user::Column::Email,
            user::Column::Password,
            user::Column::Pid,
        ])
        .filter(user::Column::Email.eq(query.email.clone()))
        .filter(user::Column::Password.eq(query.password.clone()))
        .one(&app_state.db_conn)
        .await
    {
        Ok(Some(user)) => {
            let pid = user.pid.clone();
            let uuid = Uuid::new_v4().to_string();
            let session_cache = app_state.session_cache.clone();
            session_cache
                .insert("session_".to_string() + uuid.as_str(), pid.clone())
                .await;
            HttpResponse::Ok()
                .cookie(Cookie::build("session_".to_string() + uuid.as_str(), pid).path("/").http_only(true).finish())
                .finish()
        }
        Ok(None) => HttpResponse::Unauthorized().finish(),
        Err(e) => {
            error!("{}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "User",
    responses(
        (status = 200, description = "User public info retrieved", body = UserPubInfoResponse),
        (status = 404, description = "User not found"),
        (status = 500, description = "Internal Server Error")
    ),
    params(
        ("user_pid" = String, Path, description = "The PID of the user")
    )
)]
#[get("/get_user_pub_info/{user_pid}")]
pub async fn get_user_pub_info(
    app_state: web::Data<AppState>,
    user_pid: web::Path<String>,
) -> impl Responder {
    let user = user::Entity::find()
        .filter(user::Column::Pid.eq(user_pid.into_inner()))
        .one(&app_state.db_conn)
        .await;

    match user {
        Ok(Some(user)) => HttpResponse::Ok().json(UserPubInfoResponse::from(user)),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            error!("{}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "User",
    responses(
        (status = 200, description = "Login state retrieved"),
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Internal Server Error")
    ),
    description = "Check if the user is logged in, don't need any parameters, use cookie to identify user"
)]
#[get("/get_login_state")]
pub async fn get_login_state(
    app_state: web::Data<AppState>,
    req: actix_web::HttpRequest,
) -> impl Responder {
    let (user, res) = UserAccount::new(&req, app_state.session_cache.clone()).await;
    if let Some(resp) = res {
        return resp;
    }
    if !user.is_login() {
        return HttpResponse::Unauthorized().finish();
    }
    HttpResponse::Ok().finish()
}
