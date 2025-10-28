use actix_web::HttpRequest;
use moka::future::Cache;

pub struct UserAccount {
    pid: Option<String>,
}

impl UserAccount {
    pub async fn new(req: &HttpRequest, session_cache: Cache<String, String>) -> Self {
        let cookies = req.cookies().unwrap();
        let names = cookies
            .iter()
            .enumerate()
            .map(|c| (c.0, c.1.name().to_string()))
            .collect::<Vec<(usize, String)>>();
        for name in names {
            if name.1.starts_with("session_") {
                let pid = session_cache.get(&name.1).await;
                match pid {
                    None => {
                        continue;
                    }
                    Some(pid) => {
                        return UserAccount { pid: Some(pid) };
                    }
                }
            }
        }

        UserAccount { pid: None }
    }

    pub fn get_pid(&self) -> Option<String> {
        self.pid.clone()
    }
}
