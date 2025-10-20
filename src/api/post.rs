use actix_web::{get, post, web, HttpResponse, Responder};
use sea_orm::{Order, QueryOrder, QuerySelect, Set, prelude::*};
use crate::api::request_struct::{CreatePost, GetPosts};
use crate::AppState;
use crate::db::{post ,prelude::*};

#[utoipa::path(
    tag = "Posts",
    params(GetPosts),
    responses(
        (status = 200, description = "Ok")
    )
)]
#[get("/get_posts")]
pub async fn get_posts(
    query: web::Query<GetPosts>,
    app_state: web::Data<AppState>
) -> impl Responder {
    let posts = Post::find()
        .order_by(post::Column::PostAt, Order::Desc)
        .filter(if let Some(time_before) = query.time_before {
            post::Column::PostAt.lt(DateTimeWithTimeZone::from(time_before))
        } else {
            post::Column::PostAt.lt(DateTimeWithTimeZone::from(chrono::Utc::now()))
        })
        .limit(if let Some(limit) = query.limit {
            limit as u64
        } else {
            30
        })
        .all(&app_state.db_conn)
        .await;

    match posts {
        Ok(posts) => {
            HttpResponse::Ok().json(posts)
        }
        Err(err) => {
            eprintln!("Failed to fetch posts: {}", err);
            HttpResponse::InternalServerError().body("Failed to fetch posts")
        }
    }
}

/*#[utoipa::path(
    tag = "Posts",
    responses(
        (status = 200, description = "Ok")
    )
)]
#[get("/get_popular_posts")]
pub async fn get_popular_posts(
    app_state: web::Data<AppState>,
    query: web::Query<GetPosts>,
) -> impl Responder {
    let posts = Post::find()
        .order_by(post::Column::Heart, Order::Desc)
        .limit(30)
        .all(&app_state.db_conn)
        .await;
    match posts {
        Ok(posts) => {
            HttpResponse::Ok().json(posts)
        }
        Err(_) => {
            HttpResponse::InternalServerError().body("Failed to fetch popular posts")
        }
    }
}*/

#[utoipa::path(
    tag = "Posts",
    responses(
        (status = 200, description = "Inserted a new post"),
        (status = 400, description = "Invalid user_id"),
        (status = 500, description = "Failed to insert a new post")
    )
)]
#[post("/post")]
pub async fn create_post(
    post: web::Json<CreatePost>,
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
        tags: Set(if let Some(tags) = post.tags.clone() {tags} else { Vec::new() }),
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
