use axum::{
    RequestExt, Router,
    extract::{Request, State},
    http::request::Parts,
    http::{self, StatusCode},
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

// use axum_extra::

use crate::AppState;

pub async fn dummy_auth_middleware(request: Request, next: Next) -> Response {
    // println!("request: {:#?}", request);

    let request_headers = request.headers();

    let cookie_jar = CookieJar::from_headers(request_headers);

    println!("cookie jar found in middleware: {cookie_jar:#?}");

    // let auth_header = request.headers().iter().for_each(|header| {
    //     // println!("header: {:#?}", header);
    //     if header.0.to_string().contains("authorization") {
    //         // let auth = headers::Authorization::decode(header.1)
    //         let basic_auth = headers::authorization::Basic::decode(header.1);
    //         if let Some(basic) = basic_auth {
    //             println!("user: {}, pass: {}", basic.username(), basic.password());
    //         }
    //         // println!("auth found");
    //         // println!("key is: {:#?}", header.1.to_str());
    //     }
    // });
    // println!("uri: {}", uri);
    let uri = request.uri().to_string();
    if uri.starts_with("/paint") {
        println!("middleware found a painting")
    } else if uri.starts_with("/slide") {
        println!("middleware found a slideshow")
    } else if uri.starts_with("/categor") {
        println!("middleware found a category")
    }
    let response = next.run(request).await;
    // println!("RESPONSE here: {:#?}", response);
    response
}

pub fn build_routes_auth() -> Router<AppState> {
    Router::new().route("/login", post(login)).route("/logout", post(logout))
}

#[axum::debug_handler]
pub async fn login(
    State(app_state): State<AppState>,
    TypedHeader(auth): TypedHeader<Authorization<Basic>>,
    jar: CookieJar,
) -> Result<(CookieJar, Redirect), Redirect> {
    // println!("handler auth: {:#?}", auth);

    let user = auth.username();
    let pass = auth.password();

    println!("user: {user}");
    println!("pass: {pass}");
    // println!("jar: {jar:#?}");

    let my_cookie = Cookie::build(("my_test_cookie", "v1 - 5 minutes long"))
        // .domain("dansansouci.com")
        .secure(true)
        .max_age(Duration::minutes(5))
        // .same_site(value)
        //
        .http_only(true);

    if user == "user" && pass == "pass" {
        Ok((jar.add(my_cookie), Redirect::to("/category")))
    } else {
        Err(Redirect::temporary("/login"))
    }
}

#[axum::debug_handler]
pub async fn logout(
    State(app_state): State<AppState>,
    TypedHeader(auth): TypedHeader<Authorization<Basic>>,
    jar: CookieJar,
) -> Result<(CookieJar, Redirect), Redirect> {
    // println!("handler auth: {:#?}", auth);

    let user = auth.username();
    let pass = auth.password();

    println!("user: {user}");
    println!("pass: {pass}");
    // println!("jar: {jar:#?}");

    let my_cookie = Cookie::build(("my_test_cookie", "v1 - 5 minutes long"))
        // .domain("dansansouci.com")
        .secure(true)
        .max_age(Duration::minutes(5))
        // .same_site(value)
        //
        .http_only(true);

    if user == "user" && pass == "pass" {
        Ok((jar.add(my_cookie), Redirect::to("/category")))
    } else {
        Err(Redirect::temporary("/login"))
    }
}
