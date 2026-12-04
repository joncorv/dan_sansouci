#![allow(dead_code, unused_imports, unused_variables)]
use aws_sdk_s3 as s3;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use sqlx::Pool;
use sqlx::Postgres;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

// mod basic_nav;
mod auth;
mod categories;
mod cloud_storage;
mod config;
mod cors;
mod datatypes;
mod dummy_data;
mod image_processing;
mod logging;
mod paintings;
mod slideshow;

#[derive(Debug, Clone)]
pub struct AppState {
    env: config::Environment,
    pool: Pool<Postgres>,
    s3_client: s3::Client,
    s3_bucket_name: String,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let env = config::Environment::from_env();
    let db_connection_string = std::env::var("DATABASE_URL").unwrap();
    let tcp_addr_string = std::env::var("TCP_ADDR").unwrap();

    logging::create_tracing(env);

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_string)
        .await
        .expect("can't connect to database");

    let s3_client = cloud_storage::new().await.unwrap();
    let s3_bucket_name = std::env::var("S3_BUCKET_NAME").expect("env var not found: s3 bucket name");

    let app_state = AppState {
        env,
        pool,
        s3_client,
        s3_bucket_name,
    };

    if std::env::args().any(|arg| arg == "--dummy") {
        dummy_data::seed(&app_state).await.expect("failed to seed dummy data");
        return;
    }

    let app = Router::new()
        .merge(slideshow::build_routes_slideshow())
        .merge(paintings::build_routes_paintings())
        .merge(categories::build_routes_categories())
        .merge(auth::build_routes_auth())
        .layer(axum::middleware::from_fn(auth::dummy_auth_middleware))
        .layer(cors::create_cors_layer(env))
        .layer(logging::create_trace_layer())
        .layer(DefaultBodyLimit::max(10_000_000))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind(&tcp_addr_string).await.unwrap();

    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}
