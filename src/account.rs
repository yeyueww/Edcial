use actix_web::{HttpRequest, HttpResponse};
use moka::future::Cache;

pub struct UserAccount {
    pid: Option<String>,
    login: bool,
}

impl UserAccount {
    pub async fn new(
        req: &HttpRequest,
        session_cache: Cache<String, String>,
    ) -> (Self, Option<HttpResponse>) {
        let cookies = req.cookies().unwrap();
        let names = cookies
            .iter()
            .enumerate()
            .map(|c| (c.0, c.1.name().to_string()))
            .collect::<Vec<(usize, String)>>();
        for name in names {
            if name.1.starts_with("session_") {
                return (
                    UserAccount {
                        pid: session_cache.get(&name.1).await,
                        login: true,
                    },
                    None,
                );
            }
        }
        (
            UserAccount {
                pid: None,
                login: false,
            },
            None,
        )
    }

    pub fn is_login(&self) -> bool {
        self.login
    }

    pub fn get_pid(&self) -> Option<String> {
        self.pid.clone()
    }
}
