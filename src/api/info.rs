use std::env;
use actix_web::{get, HttpResponse, Responder};

#[utoipa::path(
    tag = "Info",
    responses(
        (status = 200, description = "Get server name")
    )
)]
#[get("/get_server_name")]
async fn get_server_name() -> impl Responder {
    dotenvy::dotenv().ok();
    let server_name = env::var("SERVER_NAME").expect("SERVER_NAME is not set in .env file");
    HttpResponse::Ok().body(server_name)
}