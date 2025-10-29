use crate::AppState;
use crate::account::UserAccount;
use crate::api::request_struct::post::*;
use crate::api::response_struct::post::*;
use crate::db::{heart, post, prelude::*, user};
use actix_web::{HttpRequest, HttpResponse, Responder, get, post, web};
use log::error;
use sea_orm::{Order, QueryOrder, QuerySelect, Set, prelude::*};

#[utoipa::path(
    tag = "Post",
    responses(
        (status = 200, description = "Ok", body = Vec<PostResponse>),
    ),
    params(
        ("time_before" = Option<String>, Query, description = "Fetch posts created before this time (UTC, ISO 8601 format)"),
        ("limit" = Option<u32>, Query, description = "Maximum number of posts to retrieve (default: 30)")
    )
)]
#[get("/get_posts")]
pub async fn get_posts(
    query: web::Query<GetPosts>,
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
        Ok(posts) => HttpResponse::Ok().json(
            posts
                .iter()
                .map(|p| PostResponse::from(p.clone()))
                .collect::<Vec<PostResponse>>(),
        ),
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
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Failed to insert a new post")
    ),
    description = "Create a new post.\nRequires user to be logged in."
)]
#[post("/post")]
pub async fn create_post(
    post: web::Json<CreatePost>,
    req: HttpRequest,
    app_state: web::Data<AppState>,
) -> impl Responder {
    let user_account = UserAccount::new(&req, app_state.session_cache.clone()).await;

    let user_pid = match user_account.get_pid() {
        Some(pid) => pid,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let new_post = post::ActiveModel {
        user_pid: Set(user_pid),
        text: Set(post.text.clone()),
        tags: Set(if let Some(tags) = post.tags.clone() {
            tags
        } else {
            Vec::new()
        }),
        post_at: Set(DateTimeWithTimeZone::from(chrono::Utc::now())),
        ..Default::default()
    };

    match new_post.insert(&app_state.db_conn).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => {
            eprintln!("{}", e);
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
    description = "Get popular posts from popular_cache."
)]
#[get("/get_popular_posts")]
pub async fn get_popular_posts(app_state: web::Data<AppState>) -> impl Responder {
    let cache = app_state.popular_cache.clone();
    let popular_posts = cache.get(&0).await;
    match popular_posts {
        Some(posts) => HttpResponse::Ok().json(
            posts
                .iter()
                .map(|p| PostResponse::from(p.clone()))
                .collect::<Vec<PostResponse>>(),
        ),
        None => {
            error!("Cache miss for popular posts");
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "Post",
    responses(
        (status = 200, description = "Ok", body = Vec<GetLikedPostsResponse>),
        (status = 400, description = "No post_ids provided"),
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Failed to fetch likes")
    ),
    description = "Check if user has liked the given post_ids. Changed to POST method for HTTP compliance (arrays in body).",
    params(GetLikedPosts)
)]
#[get("/get_liked_posts")]
pub async fn get_liked_posts(
    app_state: web::Data<AppState>,
    req: HttpRequest,
    query: web::Query<GetLikedPosts>,
) -> impl Responder {
    let user_account = UserAccount::new(&req, app_state.session_cache.clone()).await;

    let user_pid = match user_account.get_pid() {
        Some(pid) => pid,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let likes = heart::Entity::find()
        .filter(heart::Column::UserPid.eq(user_pid))
        .filter(heart::Column::PostId.is_in(query.post_ids.clone()))
        .all(&app_state.db_conn)
        .await;

    match likes {
        Ok(likes) => HttpResponse::Ok().json(
            likes
                .iter()
                .map(|l| GetLikedPostsResponse::from(l.clone()))
                .collect::<Vec<GetLikedPostsResponse>>(),
        ),
        Err(error) => {
            error!("{}", error);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "Post",
    responses(
        (status = 200, description = "Ok", body = Vec<GetLikedCommentsResponse>),
        (status = 400, description = "No comment_ids provided"),
        (status = 401, description = "User not logged in"),
        (status = 500, description = "Failed to fetch likes")
    ),
    description = "Check if user has liked the given comment_ids. Changed to POST method for HTTP compliance (arrays in body).",
    params(GetLikedComments)
)]
#[get("/get_liked_comment")]
pub async fn get_liked_comment(
    app_state: web::Data<AppState>,
    req: HttpRequest,
    query: web::Query<GetLikedComments>,
) -> impl Responder {
    let user_account = UserAccount::new(&req, app_state.session_cache.clone()).await;

    let user_pid = match user_account.get_pid() {
        Some(pid) => pid,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let likes = heart::Entity::find()
        .filter(heart::Column::UserPid.eq(user_pid))
        .filter(heart::Column::CommentId.is_in(query.comment_ids.clone()))
        .all(&app_state.db_conn)
        .await;

    match likes {
        Ok(likes) => HttpResponse::Ok().json(
            likes
                .iter()
                .map(|l| GetLikedCommentsResponse::from(l.clone()))
                .collect::<Vec<GetLikedCommentsResponse>>(),
        ),
        Err(error) => {
            error!("{}", error);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    tag = "Post",
    responses(
        (status = 200, description = "Ok", body = Vec<PostResponse>),
    ),
    params(
        ("user_pid" = String, Query, description = "The PID of the user"),
        ("time_before" = Option<String>, Query, description = "Fetch posts created before this time (UTC, ISO 8601 format)"),
        ("limit" = Option<u32>, Query, description = "Maximum number of posts to retrieve (default: 30)")
    )
)]
#[get("/get_personal_post")]
pub async fn get_personal_post(
    app_state: web::Data<AppState>,
    query: web::Query<GetPersonalPosts>,
) -> impl Responder {
    let posts = Post::find()
        .find_also_related(User)
        .filter(user::Column::Pid.eq(query.user_pid.clone()))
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
        Ok(person_posts) => HttpResponse::Ok().json(
            person_posts
                .iter()
                .map(|p| PostResponse::from(p.clone()))
                .collect::<Vec<PostResponse>>(),
        ),
        Err(err) => {
            error!("Failed to fetch personal posts: {}", err);
            HttpResponse::InternalServerError().finish()
        }
    }
}