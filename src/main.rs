use sea_orm::{ColumnTrait, QuerySelect};
mod api;

mod db;
mod middleware;

use actix_web::{web, App, HttpServer};
use migration::{Migrator, MigratorTrait};
use moka::future::Cache;
use sea_orm::{ConnectOptions, Database, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use std::env;
use std::time::Duration;
use actix_cors::Cors;
use log::{error, info};
use sea_orm::prelude::DateTimeWithTimeZone;
use utoipa::openapi::Contact;
use utoipa_actix_web::AppExt;
use utoipa_swagger_ui::SwaggerUi;

use crate::api::*;
use crate::db::{post, user};
use crate::db::prelude::{Post, User};

#[derive(Debug, Clone)]
struct AppState {
    db_conn: DatabaseConnection,
    cache: Cache<u64, Vec<(post::Model, Option<user::Model>)>>,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    dotenvy::dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");
    let host = env::var("HOST").expect("HOST is not set in .env file");
    let port = env::var("PORT").expect("PORT is not set in .env file");
    let server_url = format!("{host}:{port}");

    let mut connect_option = ConnectOptions::new(db_url);
    connect_option.max_connections(10)
        .connect_timeout(Duration::from_secs(5))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8))
        .sqlx_logging(false) // disable SQLx logging
        .sqlx_logging_level(log::LevelFilter::Info);

    let conn = Database::connect(connect_option).await.unwrap();
    Migrator::up(&conn, None).await.unwrap();
    let cache: Cache<u64, Vec<(post::Model, Option<user::Model>)>> = Cache::new(1_000);


    info!("伺服器啟動於 http://{}", server_url);
    info!("API 文件： http://{}/api/swagger-ui/", server_url);

    let value = (conn.clone(), cache.clone());
    tokio::spawn(async move {
        loop {
            let popular_posts = Post::find()
                .find_also_related(User)
                .filter(post::Column::PostAt.gt(DateTimeWithTimeZone::from(chrono::Utc::now() - chrono::Duration::days(7))))
                .order_by(post::Column::Heart, sea_orm::Order::Desc)
                .limit(100)
                .all(&value.0)
                .await;
            match popular_posts {
                Ok(posts) => {
                    value.1.insert(0, posts).await;
                }
                Err(e) => {
                    error!("Failed to fetch popular posts for cache update: {}", e);
                }
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .allow_private_network_access()
            .max_age(3600);
        App::new()
            .app_data(web::Data::new( AppState {
                db_conn: conn.clone(),
                cache: cache.clone(),
            }))
            .wrap(middleware::session_refresh::SessionRefresh)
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
    cfg
        .service(get_posts)
        .service(create_post)
        .service(create_user)
        .service(login)
        .service(get_like_for_person)
        .service(get_popular_posts)
        .service(heart_post)
    ;
}