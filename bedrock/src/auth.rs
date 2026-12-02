use axum::{
    Router,
    extract::Request,
    http,
    middleware::{self, Next},
    response::Response,
    routing::get,
};

// let shit = middleware::from_fn_with_state(state, f)

pub async fn dummy_auth_middleware(request: Request, next: Next) -> Response {
    // println!("REQUEST here: {:#?}", request);

    let uri = request.uri().to_string();

    let auth_header = request.headers().iter().for_each(|header| {
        // println!("header: {:#?}", header);

        if header.0.to_string().contains("authorization") {
            println!("auth found");

            println!("key is: {:#?}", header.1.to_str());
        }
    });

    // println!("uri: {}", uri);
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
