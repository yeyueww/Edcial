use actix_web::{get, post, web, HttpResponse, Responder, HttpRequest};
use log::error;
use sea_orm::{Order, QueryOrder, QuerySelect, Set, prelude::*};
use crate::api::request_struct::{CreatePost, GetPopularPosts, GetPosts};
use crate::api::response_struct::post::{GetLikeForPersonResponse, PostResponse};
use crate::AppState;
use crate::db::{heart, post, prelude::*, user};

#[utoipa::path(
    tag = "Post",
    responses(
        (status = 200, description = "Ok", body = Vec<PostResponse>),
    )
)]
#[get("/get_posts")]
pub async fn get_posts(
    query: web::Json<GetPosts>,
    app_state: web::Data<AppState>,
) -> impl Responder {
    let posts = Post::find()
        .find_also_related(User)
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
            HttpResponse::Ok().json(posts.iter().map(|p| PostResponse::from(p.clone())).collect::<Vec<PostResponse>>())
        }
        Err(err) => {
            eprintln!("Failed to fetch posts: {}", err);
            HttpResponse::InternalServerError().body("Failed to fetch posts")
        }
    }
}

#[utoipa::path(
    tag = "Post",
    responses(
        (status = 200, description = "Inserted a new post"),
        (status = 400, description = "Invalid user_pid"),
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Failed to insert a new post")
    )
)]
#[post("/post")]
pub async fn create_post(
    post: web::Json<CreatePost>,
    req: HttpRequest,
    app_state: web::Data<AppState>
) -> impl Responder {
    let user_pid = match get_pid_from_request(&req) {
        Some(pid) => pid,
        None => {
            return HttpResponse::Unauthorized().finish();
        }
    };

    match User::find()
        .column(user::Column::Pid)
        .filter(user::Column::Pid.eq(user_pid.clone()))
        .one(&app_state.db_conn)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return HttpResponse::BadRequest().finish(),
        Err(e) => {
            eprintln!("check user failed: {e}");
            return HttpResponse::InternalServerError().finish();
        }
    }

    let new_post = post::ActiveModel {
        user_pid: Set(user_pid),
        text: Set(post.text.clone()),
        tags: Set(if let Some(tags) = post.tags.clone() {tags} else { Vec::new() }),
        post_at: Set(DateTimeWithTimeZone::from(chrono::Utc::now())),
        ..Default::default()
    };

    match new_post.insert(&app_state.db_conn).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => {
            eprintln!("{}",e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "Post",
    responses(
        (status = 200, description = "Ok", body = Vec<PostResponse>),
        (status = 500, description = "Failed to fetch popular posts")
    ),
    description = "Get popular posts from cache."
)]
#[get("/get_popular_posts")]
pub async fn get_popular_posts(
    app_state: web::Data<AppState>,
    _query: web::Json<GetPopularPosts>
) -> impl Responder {
    let cache = app_state.cache.clone();
    let popular_posts = cache.get(&0).await;
    match popular_posts {
        Some(posts) => {
            HttpResponse::Ok().json(posts.iter().map(|p| PostResponse::from(p.clone())).collect::<Vec<PostResponse>>())
        }
        None => {
            error!("Cache miss for popular posts");
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "Post",
    responses(
        (status = 200, description = "Ok", body = Vec<GetLikeForPersonResponse>),
        (status = 400, description = "No post_ids or comment_ids provided or both provided"),
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Failed to fetch likes")
    ),
    description = "If user has login, get if it liked for the given post_ids or comment_ids."
)]
#[get("/get_like_for_person")]
pub async fn get_like_for_person(
    app_state: web::Data<AppState>,
    req: HttpRequest,
    post_ids: web::Json<Option<Vec<i32>>>,
    comment_ids: web::Json<Option<Vec<i32>>>,
) -> impl Responder {
    let user_pid = match get_pid_from_request(&req) {
        Some(pid) => pid,
        None => {
            return HttpResponse::Unauthorized().finish();
        }
    };

    if (post_ids.is_none() && comment_ids.is_none()) || (post_ids.is_some() && comment_ids.is_some()) {
        return HttpResponse::BadRequest().finish();
    }

    let likes = heart::Entity::find()
        .filter(heart::Column::UserPid.eq(user_pid))
        .filter(
            if let Some(post_ids) = post_ids.as_ref() {
                heart::Column::PostId.is_in(post_ids.clone())
            } else if let Some(comment_ids) = comment_ids.as_ref() {
                heart::Column::CommentId.is_in(comment_ids.clone())
            } else {
                return HttpResponse::BadRequest().finish();
            }
        )
        .all(&app_state.db_conn)
        .await;

    match likes {
        Ok(likes) => {
            HttpResponse::Ok().json(likes.iter().map(|l| GetLikeForPersonResponse::from(l.clone())).collect::<Vec<GetLikeForPersonResponse>>())
        }
        Err(error) => {
            error!("{}", error);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub fn get_pid_from_request(req: &HttpRequest) -> Option<String> {
    if let Some(cookie) = req.cookie("Session") {
        Some(cookie.value().to_string())
    } else {
        None
    }
}