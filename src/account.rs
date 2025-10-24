use crate::db::user;
use actix_web::{HttpRequest, HttpResponse};
use log::error;
use moka::future::Cache;
use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
use sea_orm::{DatabaseConnection, EntityTrait};

pub struct UserAccount {
    pid: Option<String>,
    login: bool,
}

impl UserAccount {
    pub async fn new(
        req: &HttpRequest,
        session_cache: Cache<String, String>,
        db_conn: DatabaseConnection,
    ) -> (Self, Option<HttpResponse>) {
        // Check for "Session" cookie
        if let Some(cookie) = req.cookie("Session") {
            let pid = session_cache.get(&cookie.value().to_string()).await;
            // If pid is found in cache, verify it against the database
            if let Some(pid) = pid {
                let user = user::Entity::find()
                    .filter(user::Column::Pid.eq(pid.clone()))
                    .one(&db_conn)
                    .await;
                match user {
                    // User found
                    Ok(Some(_)) => (
                        UserAccount {
                            pid: Some(pid),
                            login: true,
                        },
                        None,
                    ),
                    // User not found
                    Ok(None) => (
                        UserAccount {
                            pid: None,
                            login: false,
                        },
                        Some(HttpResponse::Unauthorized().finish()),
                    ),
                    // Database error
                    Err(e) => {
                        error!("Database error while fetching user: {}", e);
                        (
                            UserAccount {
                                pid: None,
                                login: false,
                            },
                            Some(
                                HttpResponse::InternalServerError()
                                    .body(format!("Database error: {}", e)),
                            ),
                        )
                    }
                }
            } else {
                // PID not found in cache
                (
                    UserAccount {
                        pid: None,
                        login: false,
                    },
                    None,
                )
            }
        } else {
            // No "Session" cookie found
            (
                UserAccount {
                    pid: None,
                    login: false,
                },
                None,
            )
        }
    }

    pub fn is_login(&self) -> bool {
        self.login
    }

    pub fn get_pid(&self) -> Option<String> {
        self.pid.clone()
    }
}
