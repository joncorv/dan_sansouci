use axum::http::{HeaderValue, Method, header::CONTENT_TYPE, request::Parts};
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

use crate::config::Environment;

pub fn create_cors_layer(env: Environment) -> CorsLayer {
    match env {
        Environment::Dev => CorsLayer::very_permissive(),
        Environment::Prod => CorsLayer::new()
            .allow_origin(AllowOrigin::predicate(is_allowed_origin))
            .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
            .allow_headers([CONTENT_TYPE])
            .allow_credentials(true),
    }
}

fn is_allowed_origin(origin: &HeaderValue, _request: &Parts) -> bool {
    let origin = origin.to_str().unwrap_or_default();

    let is_website = origin == "https://dansansouci.com" || origin == "https://www.dansansouci.com";
    let is_preview = origin.starts_with("https://") && origin.ends_with("-dan-sansouci.joncorv.workers.dev");

    is_website || is_preview
}
