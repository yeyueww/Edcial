mod account;
mod api;
mod db;
mod middleware;

use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use log::{error, info};
use migration::{Migrator, MigratorTrait};
use moka::future::Cache;
use sea_orm::{
    ColumnTrait, ConnectOptions, Database, DatabaseConnection, EntityTrait, QueryFilter,
    QueryOrder, QuerySelect, prelude::DateTimeWithTimeZone,
};
use std::{env, time::Duration};
use utoipa::openapi::Contact;
use utoipa_actix_web::AppExt;
use utoipa_swagger_ui::SwaggerUi;

use crate::api::*;
use crate::db::{
    post,
    prelude::{Post, User},
    user,
};

#[derive(Debug, Clone)]
struct AppState {
    db_conn: DatabaseConnection,
    popular_cache: Cache<u64, Vec<(post::Model, Option<user::Model>)>>,
    session_cache: Cache<String, String>,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    dotenvy::dotenv().ok();

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");
    let host = env::var("HOST").expect("HOST is not set in .env file");
    let port = env::var("PORT").expect("PORT is not set in .env file");
    let server_url = format!("{host}:{port}");

    let cors_allow_origin = env::var("CORS_ALLOW_ORIGIN");
    let cors_allow_methods = env::var("CORS_ALLOW_METHODS")
        .unwrap_or_else(|_| "GET,POST,PUT,DELETE,OPTIONS".to_string());
    let cors_allow_headers = env::var("CORS_ALLOW_HEADERS");

    let mut connect_option = ConnectOptions::new(db_url);
    connect_option
        .max_connections(10)
        .connect_timeout(Duration::from_secs(5))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(false) // disable SQLx logging
        .sqlx_logging_level(log::LevelFilter::Info);

    let database_conn = Database::connect(connect_option).await.unwrap();
    Migrator::up(&database_conn, None).await.unwrap();

    let popular_cache: Cache<u64, Vec<(post::Model, Option<user::Model>)>> =
        Cache::new(32 * 1024 * 1024); // 32 MB
    let session_cache: Cache<String, String> = Cache::builder()
        .time_to_idle(Duration::from_secs(60 * 60 * 24 * 7)) // 7 days
        .max_capacity(128 * 1024 * 1024) // 128 MB
        .build();

    info!("伺服器啟動於 http://{}", server_url);
    info!("API 文件： http://{}/api/swagger-ui/", server_url);

    let value = (database_conn.clone(), popular_cache.clone());
    // Spawn a background task to update popular_cache every minute
    tokio::spawn(async move {
        loop {
            let popular_posts = Post::find()
                .find_also_related(User)
                .filter(post::Column::PostAt.gt(DateTimeWithTimeZone::from(
                    chrono::Utc::now() - chrono::Duration::days(7),
                )))
                .order_by(post::Column::Heart, sea_orm::Order::Desc)
                .limit(100)
                .all(&value.0)
                .await;
            match popular_posts {
                Ok(posts) => {
                    value.1.insert(0, posts).await;
                }
                Err(e) => {
                    error!(
                        "Failed to fetch popular posts for popular_cache update: {}",
                        e
                    );
                }
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });

    HttpServer::new(move || {
        let mut cors = Cors::default()
            .allowed_methods(cors_allow_methods.split(',').collect::<Vec<&str>>())
            .supports_credentials();
        match cors_allow_origin.clone() {
            Ok(allow_origin) => {
                cors = cors.allowed_origin(allow_origin.as_str());
            }
            Err(_) => {
                // For DEV
                cors = cors.allowed_origin("http://localhost:5173");
            }
        }
        match cors_allow_headers.clone() {
            Ok(headers) => {
                cors = cors.allowed_headers(headers.split(',').collect::<Vec<&str>>());
            }
            Err(_) => {
                cors = cors.allow_any_header();
            }
        }
        App::new()
            .app_data(web::Data::new(AppState {
                db_conn: database_conn.clone(),
                popular_cache: popular_cache.clone(),
                session_cache: session_cache.clone(),
            }))
            .wrap(cors)
            .into_utoipa_app()
            .service(utoipa_actix_web::scope("/api/v1").configure(config))
            .openapi_service(|mut api| {
                api.info.title = "Edcial API".to_string();
                api.info.version = "1.0.0".to_string();
                api.info.description =
                    Some("A decentralized social platform designed for students.".to_string());
                api.info.contact = Some(
                    Contact::builder()
                        .name(Some("Yeyue"))
                        .email(Some("support@edcial.org"))
                        .build(),
                );
                api.tags = Some(vec![
                    utoipa::openapi::Tag::new("Post"),
                    utoipa::openapi::Tag::new("User"),
                    utoipa::openapi::Tag::new("User Action"),
                ]);
                SwaggerUi::new("/api/swagger-ui/{_:.*}").url("/api/openapi.json", api)
            })
            .into_app()
    })
    .bind(server_url)?
    .run()
    .await
}

fn config(cfg: &mut utoipa_actix_web::service_config::ServiceConfig) {
    cfg.service(get_posts)
        .service(create_post)
        .service(create_user)
        .service(login)
        .service(get_liked_posts)
        .service(get_liked_comment)
        .service(get_popular_posts)
        .service(heart_post)
        .service(login_state)
        .service(get_personal_post)
        .service(get_user_pub_info)
        .service(update_user_bio)
        .service(get_self_pub_info)
        .service(change_name)
        .service(get_server_name);
}
