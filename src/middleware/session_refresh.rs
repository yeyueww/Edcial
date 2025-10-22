use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error,
};
use actix_web::cookie::{Cookie, time::Duration};
use futures_util::future::LocalBoxFuture;
use std::future::{ready, Ready};

pub struct SessionRefresh;

impl<S, B> Transform<S, ServiceRequest> for SessionRefresh
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = SessionRefreshMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(SessionRefreshMiddleware { service }))
    }
}

pub struct SessionRefreshMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for SessionRefreshMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let session_cookie = req.cookie("Session");
        let fut = self.service.call(req);

        Box::pin(async move {
            let mut res = fut.await?;

            if let Some(cookie) = session_cookie {
                let refreshed_cookie = Cookie::build("Session", cookie.value().to_string())
                    .path("/")
                    .http_only(true)
                    .max_age(Duration::days(5))
                    .finish();

                res.response_mut().add_cookie(&refreshed_cookie).ok();
            }

            Ok(res)
        })
    }
}
