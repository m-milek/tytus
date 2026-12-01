use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};

use super::{
    http_error::ApiError,
    sessions::{self, Sessions},
};

pub const SESSION_COOKIE: &str = "tytus_session";

pub async fn require_session(
    State(sessions): State<Sessions>,
    jar: CookieJar,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let has_session = jar
        .get(SESSION_COOKIE)
        .is_some_and(|session_cookie| sessions.is_valid(session_cookie.value()));
    if !has_session {
        return Err(ApiError::NotLoggedIn);
    }
    Ok(next.run(request).await)
}

pub fn session_cookie(token: String, secure: bool) -> Cookie<'static> {
    let max_age = time::Duration::seconds(sessions::LIFETIME.as_secs() as i64);
    Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Strict)
        .secure(secure)
        .max_age(max_age)
        .build()
}

pub fn removal_cookie() -> Cookie<'static> {
    Cookie::build(SESSION_COOKIE).path("/").build()
}
