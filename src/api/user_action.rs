use actix_web::{post, web, HttpRequest, HttpResponse, Responder};
use sea_orm::{EntityTrait, ActiveModelTrait, ColumnTrait, QueryFilter, Set};
use crate::api::get_pid_from_request;
use crate::AppState;
use crate::db::heart;
use crate::db::prelude::Heart;

#[utoipa::path(
    tag = "User Action",
    responses(
        (status = 200, description = "Heart added or removed"),
        (status = 400, description = "Bad request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
#[post("/heart_post")]
pub async fn heart_post(
    app_state: web::Data<AppState>,
    post_id: web::Json<Option<u64>>,
    comment_id: web::Json<Option<u64>>,
    req: HttpRequest,
) -> impl Responder {
    let user_pid = match get_pid_from_request(&req) {
        None => {
            return HttpResponse::Unauthorized().finish();
        }
        Some(pid) => {
            pid
        }
    };

    if (post_id.is_none() && comment_id.is_none()) || (post_id.is_some() && comment_id.is_some()) {
        return HttpResponse::BadRequest().finish();
    }

    let post_id_value = post_id.unwrap_or(0) as i64;
    let comment_id_value = comment_id.unwrap_or(0) as i64;

    let existing_heart = Heart::find()
        .filter(heart::Column::UserPid.eq(user_pid.clone()))
        .filter(heart::Column::PostId.eq(post_id_value))
        .filter(heart::Column::CommentId.eq(comment_id_value))
        .one(&app_state.db_conn)
        .await;

    match existing_heart {
        Ok(Some(heart_model)) => {
            let active_model: heart::ActiveModel = heart_model.into();
            match active_model.delete(&app_state.db_conn).await {
                Ok(_) => HttpResponse::Ok().body("Heart removed"),
                Err(e) => {
                    eprintln!("Failed to remove heart: {}", e);
                    HttpResponse::InternalServerError().body("Failed to remove heart")
                }
            }
        }
        Ok(None) => {
            let new_heart = heart::ActiveModel {
                user_pid: Set(user_pid),
                post_id: Set(post_id_value),
                comment_id: Set(comment_id_value),
                ..Default::default()
            };

            match new_heart.insert(&app_state.db_conn).await {
                Ok(_) => HttpResponse::Ok().body("Hearted"),
                Err(e) => {
                    eprintln!("Failed to add heart: {}", e);
                    HttpResponse::InternalServerError().body("Failed to add heart")
                }
            }
        }
        Err(e) => {
            eprintln!("Failed to query heart: {}", e);
            HttpResponse::InternalServerError().body("Failed to query heart")
        }
    }
}

pub async fn repost_post() -> impl Responder {
    todo!();
    HttpResponse::Ok().body("Repost")
}