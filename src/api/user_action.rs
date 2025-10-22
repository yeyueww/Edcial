use actix_web::{web, HttpRequest, HttpResponse, Responder};
use crate::api::get_pid_from_request;
use crate::AppState;

pub async fn heart_post(
    app_state: web::Data<AppState>,
    post_id: web::Json<Option<u64>>,
    comment_id: web::Json<Option<u64>>,
    req: HttpRequest,
) -> impl Responder {
    todo!();
    let user_pid = match get_pid_from_request(&req) {
        None => {
            return HttpResponse::Unauthorized().finish();
        }
        Some(pid) => {
            pid
        }
    };


    HttpResponse::Ok().body("Hearted a post")
}