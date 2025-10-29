use actix_web::cookie::{time, Cookie, SameSite};
use actix_web::{HttpResponse, Responder, get, post, web};
use actix_web::cookie::time::OffsetDateTime;
use log::error;
use sea_orm::prelude::*;
use sea_orm::{ActiveModelTrait, EntityTrait, QueryFilter, QuerySelect, Set};

use crate::AppState;
use crate::account::UserAccount;
use crate::api::request_struct::user::*;
use crate::api::response_struct::user::*;
use crate::db::user;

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
        .column(user::Column::Email)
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
        pid: Set(format!("did:edcial:{}", Uuid::now_v7().to_string())),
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
    req: actix_web::HttpRequest,
) -> impl Responder {
    let user_account = UserAccount::new(&req, app_state.session_cache.clone()).await;
    if user_account.get_pid().is_some() {
        return HttpResponse::Ok().finish();
    }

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
                .cookie(
                    Cookie::build("session_".to_string() + uuid.as_str(), pid)
                        .path("/")
                        .http_only(true)
                        .same_site(SameSite::None)
                        .secure(true)
                        .expires(OffsetDateTime::now_utc() + time::Duration::days(7))
                        .finish(),
                )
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
    ),
    description = "Check if the user is logged in, don't need any parameters, use cookie to identify user"
)]
#[get("/login_state")]
pub async fn login_state(
    app_state: web::Data<AppState>,
    req: actix_web::HttpRequest,
) -> impl Responder {
    let user_account = UserAccount::new(&req, app_state.session_cache.clone()).await;
    if user_account.get_pid().is_none() {
        return HttpResponse::Unauthorized().finish();
    }
    HttpResponse::Ok().finish()
}

#[utoipa::path(
    tag = "User",
    responses(
        (status = 200, description = "User bio updated"),
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Internal Server Error"),
    ),
    description = "Update the user's bio, use cookie to identify user"
)]
#[post("/update_bio")]
pub async fn update_user_bio(
    app_state: web::Data<AppState>,
    req: actix_web::HttpRequest,
    query: web::Json<UpdateBioRequest>,
) -> impl Responder {
    let user_account = UserAccount::new(&req, app_state.session_cache.clone()).await;

    let user_pid = match user_account.get_pid() {
        Some(pid) => pid,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let user = user::Entity::find()
        .filter(user::Column::Pid.eq(user_pid.clone()))
        .one(&app_state.db_conn)
        .await;

    match user {
        Ok(Some(user_model)) => {
            let mut active_model: user::ActiveModel = user_model.into();
            active_model.bio = Set(Some(query.bio.clone()));
            match active_model.update(&app_state.db_conn).await {
                Ok(_) => HttpResponse::Ok().finish(),
                Err(e) => {
                    error!("Failed to update bio: {}", e);
                    HttpResponse::InternalServerError().finish()
                }
            }
        }
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            error!("Failed to find user: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "User",
    responses(
        (status = 200, description = "Self user info retrieved", body = UserPubInfoResponse),
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Internal Server Error")
    ),
    description = "Get the info of the logged-in user, use cookie to identify user"
)]
#[get("/get_self_pub_info")]
async fn get_self_pub_info(
    app_state: web::Data<AppState>,
    req: actix_web::HttpRequest,
) -> impl Responder {
    let user_account = UserAccount::new(&req, app_state.session_cache.clone()).await;

    let user_pid = match user_account.get_pid() {
        Some(pid) => pid,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let user = user::Entity::find()
        .filter(user::Column::Pid.eq(user_pid))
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
        (status = 200, description = "User name changed"),
        (status = 400, description = "new_name is empty or too long(64 chars max)"),
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Internal Server Error"),
    ),
    description = "Change the user's name, use cookie to identify user"
)]
#[post("/change_name/{new_name}")]
async fn change_name(
    app_state: web::Data<AppState>,
    req: actix_web::HttpRequest,
    new_name: web::Path<String>,
) -> impl Responder {
    if new_name.is_empty() || new_name.len() > 64 {
        return HttpResponse::BadRequest().finish();
    }

    let user_account = UserAccount::new(&req, app_state.session_cache.clone()).await;

    let user_pid = match user_account.get_pid() {
        Some(pid) => pid,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let user = user::Entity::find()
        .filter(user::Column::Pid.eq(user_pid))
        .one(&app_state.db_conn)
        .await;

    match user {
        Ok(Some(user_model)) => {
            let mut active_model: user::ActiveModel = user_model.into();
            active_model.name = Set(new_name.into_inner());
            match active_model.update(&app_state.db_conn).await {
                Ok(_) => HttpResponse::Ok().finish(),
                Err(e) => {
                    error!("Failed to update name: {}", e);
                    HttpResponse::InternalServerError().finish()
                }
            }
        }
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            error!("Failed to find user: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
