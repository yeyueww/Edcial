mod api;

mod db;

use crate::api::*;
use actix_web::{web, App, HttpServer};
use migration::{Migrator, MigratorTrait};
use sea_orm::{Database, DatabaseConnection};
use std::env;
use log::info;
use utoipa::openapi::Contact;
use utoipa_actix_web::AppExt;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Debug, Clone)]
struct AppState {
    db_conn: DatabaseConnection,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    dotenvy::dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");
    let host = env::var("HOST").expect("HOST is not set in .env file");
    let port = env::var("PORT").expect("PORT is not set in .env file");
    let server_url = format!("{host}:{port}");

    let conn = Database::connect(&db_url).await.unwrap();
    Migrator::up(&conn, None).await.unwrap();

    info!("伺服器啟動於 http://localhost:8000");
    info!("API 文件： http://localhost:8000/api/swagger-ui/");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(AppState {
                db_conn: conn.clone(),
            }))
            .into_utoipa_app()
            .service(utoipa_actix_web::scope("/api/v1")
                .service(get_posts)
                .service(create_post)
                .service(create_user)
            )
            .openapi_service(|mut api| {
                api.info.title = "Edcial API".to_string();
                api.info.version = "1.0.0".to_string();
                api.info.description =
                    Some("A decentralized social platform designed for students.".to_string());
                api.info.contact = Some(
                    Contact::builder()
                        .name(Some("Yeyue"))
                        .email(Some("edcial_support@yeyue.org"))
                        .build(),
                );
                SwaggerUi::new("/api/swagger-ui/{_:.*}").url("/api/openapi.json", api)
            })
            .into_app()
    })
    .bind(server_url)?
    .run()
    .await
}
