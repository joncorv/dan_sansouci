use crate::AppState;
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{
    Json, RequestExt, Router,
    extract::{Request, State},
    http::{self, StatusCode, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use axum_extra::{
    extract::cookie::{Cookie, CookieJar, Expiration},
    headers::authorization::{Basic, Credentials},
    headers::{Authorization, Header},
    typed_header::TypedHeader,
};
use cookie::time::Duration;
use serde::{Deserialize, Serialize};
use std::env::var;
use tracing::field::debug;
use tracing::{debug, error, info, warn};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoginPass {
    username: String,
    password: String,
}

pub fn build_routes_auth() -> Router<AppState> {
    Router::new().route("/login", post(login)).route("/logout", post(logout))
}

#[axum::debug_handler]
pub async fn logout(jar: CookieJar) -> impl IntoResponse {
    // debug!("user logged out");
    jar.remove(Cookie::from("session"))
}

#[axum::debug_handler]
pub async fn login(
    // State(app_state): State<AppState>,
    jar: CookieJar,
    Json(login_pass): Json<LoginPass>,
) -> Result<(CookieJar, String), (StatusCode, String)> {
    // debug!("handler auth: {:#?}", login_pass);

    let user = login_pass.username;
    let pass = login_pass.password.into_bytes();

    let secret_password = "secret".to_string().into_bytes();
    let argon2 = Argon2::default();
    let secret_password_hashed = argon2.hash_password(&secret_password).unwrap().to_string();

    // let (user_1, user_2) = if let Ok(u1) = var("USERNAME_1")
    //     && let Ok(u2) = var("USERNAME_1")
    // {
    //     (u1, u2)
    // } else {
    //     error!("major error. login cannot find env vars");
    // };
    //

    let (user_1, user_2, password_1_hash, password_2_hash);
    if let Ok(u1) = var("USERNAME_1")
        && let Ok(u2) = var("USERNAME_2")
        && let Ok(p1h) = var("PASSWORD_1_HASH")
        && let Ok(p2h) = var("PASSWORD_2_HASH")
    {
        user_1 = u1;
        user_2 = u2;
        password_1_hash = p1h;
        password_2_hash = p2h;
    } else {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, "Please contact the administrator".into()));
    }

    debug!(secret_password_hashed);

    let parsed_hash = PasswordHash::new(&secret_password_hashed).unwrap();
    let password_match = Argon2::default().verify_password(&pass, &parsed_hash).is_ok();

    if password_match {
        info!(user, "has successfully authenticated. Building cookie now.");
        let my_cookie = Cookie::build(("session", "2b16017c-cec7-419a-b63d-17700e8f525e"))
            .secure(true)
            .max_age(Duration::minutes(60))
            .same_site(cookie::SameSite::Strict)
            .http_only(true);

        Ok((jar.add(my_cookie), "hey you are authorized".into()))
    } else {
        info!(user, "user wasn't authorized");
        Err((StatusCode::UNAUTHORIZED, "You're an idiot".into()))
    }
}

pub async fn dummy_auth_middleware(request: Request, next: Next) -> Response {
    let request_headers = request.headers();
    let cookie_jar = CookieJar::from_headers(request_headers);

    // if the request is anything with /admin
    if request.uri().path().starts_with("/admin/") {
        let mut valid_cookie_found = false;
        cookie_jar.iter().for_each(|cookie| {
            // check each cookie for success
            let cookie_data = cookie.name_value();
            let cookie_result = format!("{}{}", cookie_data.0, cookie_data.1);
            if cookie_result == "session2b16017c-cec7-419a-b63d-17700e8f525e" {
                info!("valid cookie found for prtected route");
                valid_cookie_found = true;
            }

            debug!(cookie_result, "{cookie_result}");
        });

        if !valid_cookie_found {
            return StatusCode::UNAUTHORIZED.into_response();
        }
    };

    // Return the Response
    next.run(request).await
}
