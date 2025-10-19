use actix_web::{get, post, HttpResponse, Responder, web};
use sea_orm::prelude::*;
use sea_orm::{Order, QueryOrder, QuerySelect, Set};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::AppState;
use crate::db::prelude::*;
use crate::db::post;

#[derive(Deserialize,Serialize,ToSchema)]
struct CreatePostRequest {
    pub user_id: i32,
    pub text: String,
    pub tags: Vec<String>,
}

#[utoipa::path(
    responses(
        (status = 200, description = "Ok")
    )
)]
#[get("/get_posts/{offset}")]
pub async fn get_posts(
    offset: web::Path<u32>,
    app_state: web::Data<AppState>
) -> impl Responder {
    let posts = Post::find()
        .order_by(post::Column::PostAt, Order::Desc)
        .limit(10)
        .offset(offset.into_inner() as u64)
        .all(&app_state.db_conn)
        .await;
    match posts {
        Ok(posts) => {
            HttpResponse::Ok().json(posts)
        }
        Err(_) => {
            HttpResponse::InternalServerError().body("Failed to fetch posts")
        }
    }
}

#[utoipa::path(
    responses(
        (status = 200, description = "Inserted a new post"),
        (status = 400, description = "Invalid user_id"),
        (status = 500, description = "Failed to insert a new post")
    )
)]
#[post("/post")]
pub async fn create_post(
    post: web::Json<CreatePostRequest>,
    app_state: web::Data<AppState>
) -> impl Responder {
    match User::find_by_id(post.user_id)
        .one(&app_state.db_conn)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return HttpResponse::BadRequest().body("Invalid user_id"),
        Err(e) => {
            eprintln!("check user failed: {e}");
            return HttpResponse::InternalServerError().finish();
        }
    }

    let new_post = post::ActiveModel {
        user_id: Set(post.user_id),
        text: Set(post.text.clone()),
        tags: Set(post.tags.clone()),
        post_at: Set(DateTimeWithTimeZone::from(chrono::Utc::now())),
        ..Default::default()
    };

    match new_post.insert(&app_state.db_conn).await {
        Ok(_) => HttpResponse::Ok().body("Inserted a new post"),
        Err(e) => {
            eprintln!("{}",e);
            HttpResponse::InternalServerError().body("Failed to insert a new post")
        }
    }
}