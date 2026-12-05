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
use dotenvy::var;
use serde::{Deserialize, Serialize};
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

    // generate secret hashes
    // let secret_password = "topsecret".to_string();
    // let argon2 = Argon2::default();
    // let secret_password_hashed = argon2.hash_password(secret_password.as_bytes()).unwrap().to_string();
    // let secret_password_hashed =
    //     "".to_string();
    // debug!(secret_password_hashed);
    // debug!("secret password: {:?} - {}", secret_password, secret_password_hashed);

    let (user_1, user_2, password_1_hash, password_2_hash, cookie_val);
    if let Ok(u1) = var("USERNAME_1")
        && let Ok(u2) = var("USERNAME_2")
        && let Ok(p1h) = var("PASSHASH_1")
        && let Ok(p2h) = var("PASSHASH_2")
        && let Ok(cv) = var("COOKIE_VAL")
    {
        user_1 = u1;
        user_2 = u2;
        password_1_hash = p1h;
        password_2_hash = p2h;
        cookie_val = cv;
    } else {
        error!("couldn't get the environent vars");
        return Err((StatusCode::INTERNAL_SERVER_ERROR, "Please contact the administrator".into()));
    }

    // debug!("PASSHASH_1_ENV_VAR: {}", password_1_hash);
    // debug!(
    //     "PASSHASH_1_CORRECT: {}",
    //     "$argon2id$v=19$m=19456,t=2,p=1$njumcMak91aK8jkaRGmFhQ$c2XVtKF04Ed26IxHz8jTYhwWRT9DZxlL3FZy7FcyhEY"
    // );

    let secret_password_hashed = {
        if user == user_1 {
            debug!("user 1 is a match");
            password_1_hash
        } else if user == user_2 {
            debug!("user 2 is a match");
            password_2_hash
        } else {
            debug!("no user match");
            let secret_password = uuid::Uuid::new_v4();
            let secret_password_bytes = secret_password.as_bytes();
            let argon2 = Argon2::default();
            match argon2.hash_password(secret_password_bytes) {
                Ok(hash) => hash.to_string(),
                Err(e) => {
                    error!("crash when we try to hash a dummy argon2 password: {e}");
                    return Err((StatusCode::INTERNAL_SERVER_ERROR, "Argon2 Hash bullshit error".into()));
                }
            }
        }
    };

    let parsed_hash = match PasswordHash::new(&secret_password_hashed) {
        Ok(hash) => hash,
        Err(e) => {
            error!("crash when we try to parse the hash: {}", e);
            return Err((StatusCode::INTERNAL_SERVER_ERROR, "Argon2 Hash bullshit error".into()));
        }
    };
    let password_match = Argon2::default().verify_password(&pass, &parsed_hash).is_ok();

    if password_match {
        info!(user, "has successfully authenticated. Building cookie now.");
        let my_cookie = Cookie::build(("session", cookie_val))
            .secure(true)
            .max_age(Duration::minutes(60))
            .same_site(cookie::SameSite::Strict)
            .http_only(true);

        Ok((jar.add(my_cookie), "hey you are authorized".into()))
    } else {
        info!(user, "user wasn't authorized");
        Err((StatusCode::UNAUTHORIZED, "Incorrect username or password.".into()))
    }
}

pub async fn dummy_auth_middleware(request: Request, next: Next) -> Response {
    let request_headers = request.headers();
    let cookie_jar = CookieJar::from_headers(request_headers);

    // if the request is anything with /admin
    if request.uri().path().starts_with("/admin/") {
        let mut valid_cookie_found = false;

        let cookie_safe_value;
        if let Ok(var) = var("COOKIE_VAL") {
            cookie_safe_value = var;
        } else {
            return (StatusCode::INTERNAL_SERVER_ERROR, "Please contact the administrator".to_string()).into_response();
        };

        cookie_jar.iter().for_each(|cookie| {
            // check each cookie for success
            let cookie_data = cookie.name_value();
            let cookie_result = format!("{}{}", cookie_data.0, cookie_data.1);
            let safe_cookie = format!("session{}", cookie_safe_value);
            if cookie_result == safe_cookie {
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
