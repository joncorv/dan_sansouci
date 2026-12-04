use aws_sdk_s3 as s3;
use aws_sdk_s3::primitives::ByteStream;
use axum::Json;
use axum::Router;
use axum::extract::Multipart;
use axum::extract::Path;
use axum::extract::Query;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::delete;
use axum::routing::get;
use axum::routing::patch;
use axum::routing::post;
use image::DynamicImage;
use image::ImageError;
use image::imageops;
use image::imageops::FilterType;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use sqlx::Pool;
use sqlx::Postgres;
use sqlx::postgres::PgPool;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;
use webp::Encoder;
use webp::WebPMemory;

use std::path::Path as StdPath;

use crate::AppState;
use crate::datatypes::ImageMetadata;
use crate::datatypes::ImageType::Slideshow;
use crate::datatypes::Size::{Lg, Md, Vt, Xl};
use crate::datatypes::{CategorySchema, PaintingSchema, Size, SlideshowSchema};
use crate::image_processing::process_images;

pub fn build_routes_slideshow() -> Router<AppState> {
    Router::new()
        .route("/slideshow", get(get_all_slideshows))
        .route("/admin/slideshow", get(get_all_slideshows).post(post_slideshow))
        .route("/admin/slideshow/{id}", delete(delete_slideshow).patch(patch_slideshow))
        .route("/admin/slideshow-sort", patch(sort_slideshow))
}

#[axum::debug_handler]
pub async fn post_slideshow(
    State(app_state): State<AppState>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Vec<SlideshowSchema>>), (StatusCode, String)> {
    let image_metadata = Arc::new(Mutex::new(ImageMetadata::default()));
    let id = uuid::Uuid::new_v4();

    {
        let mut lock = image_metadata.lock().await;
        lock.id = id;
        lock.image_type = Slideshow;
    }

    let mut img: Option<DynamicImage> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Multipart form error: {e}")))?
    {
        let field_name = field.name().unwrap_or_default().to_string();

        match field_name.as_str() {
            "idx" => match field.text().await {
                Ok(idx_text) => match idx_text.parse::<i32>() {
                    Ok(idx) => {
                        let mut lock = image_metadata.lock().await;
                        lock.idx = idx;
                        println!("we have an index: {}", idx);
                    }
                    Err(e) => {
                        return Err((StatusCode::BAD_REQUEST, format!("illegal idx value: {e}")));
                    }
                },
                Err(e) => {
                    return Err((StatusCode::BAD_REQUEST, format!("Multipart form error: {e}")));
                }
            },
            "img" => {
                let bytes = field.bytes().await;
                println!("we have an image attached to the form");
                match bytes {
                    Ok(bytes) => {
                        match image::load_from_memory(&bytes) {
                            Ok(img_good) => {
                                println!("hey this image works");

                                img = Some(img_good);
                            }
                            Err(e) => {
                                //
                                return Err((StatusCode::BAD_REQUEST, format!("image processing error: {e}")));
                            }
                        }
                    }
                    Err(e) => {
                        return Err((StatusCode::BAD_REQUEST, format!("Image file error: {e}")));
                    }
                }
            }
            _ => {
                return Err((StatusCode::BAD_REQUEST, "Client using illegal fields".into()));
            }
        }
    }

    let Some(img) = img else {
        return Err((StatusCode::BAD_REQUEST, "Image is required".into()));
    };

    /////////////////////////////////////////////////////////////
    ///////////////// PROCESS IMAGES ////////////////////////////
    /////////////////////////////////////////////////////////////
    process_images(&app_state, &img, Arc::clone(&image_metadata)).await?;

    {
        let slideshow = image_metadata.lock().await;

        let query_result = sqlx::query_as!(
            SlideshowSchema,
            r#"
                INSERT INTO slideshow (
                    id,
                    idx,
                    img_md,
                    img_md_width,
                    img_md_height,
                    img_lg,
                    img_lg_width,
                    img_lg_height,
                    img_xl,
                    img_xl_width,
                    img_xl_height,
                    img_vt,
                    img_vt_width,
                    img_vt_height
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            "#,
            slideshow.id,
            slideshow.idx,
            slideshow.img_md,
            slideshow.img_md_width,
            slideshow.img_md_height,
            slideshow.img_lg,
            slideshow.img_lg_width,
            slideshow.img_lg_height,
            slideshow.img_xl,
            slideshow.img_xl_width,
            slideshow.img_xl_height,
            slideshow.img_vt,
            slideshow.img_vt_width,
            slideshow.img_vt_height
        )
        .execute(&app_state.pool)
        .await;

        if let Err(e) = query_result {
            Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Database Error: {e}")))
        } else {
            let all_items = get_all_slideshows_from_database(&app_state).await?;
            Ok(all_items)
        }
    }
}

#[axum::debug_handler]
pub async fn patch_slideshow(
    State(app_state): State<AppState>,
    Path(id_to_patch): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Vec<SlideshowSchema>>), (StatusCode, String)> {
    let image_metadata = Arc::new(Mutex::new(ImageMetadata::default()));
    let mut img: Option<DynamicImage> = None;

    {
        // create new id for patch image path
        let mut lock = image_metadata.lock().await;
        lock.id = uuid::Uuid::new_v4();
    }

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Multipart form error: {e}")))?
    {
        let field_name = field.name().unwrap_or_default().to_string();

        match field_name.as_str() {
            "idx" => {
                // for now we are skipping idx. sorting is a separate function.
            }
            "img" => {
                let bytes = field.bytes().await;
                println!("we have an image attached to the form");
                match bytes {
                    Ok(bytes) => match image::load_from_memory(&bytes) {
                        Ok(img_good) => {
                            println!("hey this image works");

                            img = Some(img_good);
                        }
                        Err(e) => {
                            return Err((StatusCode::BAD_REQUEST, format!("image processing error: {e}")));
                        }
                    },
                    Err(e) => {
                        return Err((StatusCode::BAD_REQUEST, format!("Image file error: {e}")));
                    }
                }
            }
            _ => {
                return Err((StatusCode::BAD_REQUEST, "Client using illegal fields".into()));
            }
        }
    }

    /////////////////////////////////////////////////////////////
    ///////////////// PROCESS IMAGES ////////////////////////////
    /////////////////////////////////////////////////////////////
    if let Some(img) = img {
        process_images(&app_state, &img, Arc::clone(&image_metadata)).await?;

        let image_metadata = image_metadata.lock().await;
        println!("image metadata: {image_metadata:?}");

        let query_result = sqlx::query_as!(
            SlideshowSchema,
            r#"
                UPDATE slideshow 
                SET
                    img_md = $2,
                    img_md_width = $3,
                    img_md_height = $4,
                    img_lg = $5,
                    img_lg_width = $6,
                    img_lg_height = $7,
                    img_xl = $8,
                    img_xl_width = $9,
                    img_xl_height = $10,
                    img_vt = $11,
                    img_vt_width = $12,
                    img_vt_height = $13

                WHERE id = $1
            "#,
            id_to_patch,
            image_metadata.img_md,
            image_metadata.img_md_width,
            image_metadata.img_md_height,
            image_metadata.img_lg,
            image_metadata.img_lg_width,
            image_metadata.img_lg_height,
            image_metadata.img_xl,
            image_metadata.img_xl_width,
            image_metadata.img_xl_height,
            image_metadata.img_vt,
            image_metadata.img_vt_width,
            image_metadata.img_vt_height
        )
        .execute(&app_state.pool)
        .await;

        if let Err(e) = query_result {
            Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Database Error: {e}")))
        } else {
            let all_items = get_all_slideshows_from_database(&app_state).await?;
            Ok(all_items)
        }
    } else {
        Err((StatusCode::BAD_REQUEST, "Image is required".into()))
    }
}

#[axum::debug_handler]
pub async fn delete_slideshow(
    State(app_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<(StatusCode, Json<Vec<SlideshowSchema>>), (StatusCode, String)> {
    let query_result = sqlx::query_as!(
        SlideshowSchema,
        r#"
            DELETE FROM slideshow
            WHERE id = $1
        "#,
        id,
    )
    .execute(&app_state.pool)
    .await;

    if let Err(e) = query_result {
        Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Database Error: {e}")))
    } else {
        let all_items = get_all_slideshows_from_database(&app_state).await?;
        Ok(all_items)
    }
}

#[axum::debug_handler]
pub async fn sort_slideshow(State(app_state): State<AppState>, Json(uuids): Json<Vec<Uuid>>) -> impl IntoResponse {
    if uuids.is_empty() {
        return Err((StatusCode::BAD_REQUEST, String::from("Empty array")));
    }
    let indexes: Vec<i32> = (0..uuids.len()).map(|num| num as i32).collect();
    let sort_result = sqlx::query_as!(
        SlideshowSchema,
        r#"
            UPDATE slideshow as old_slides
            SET
                idx = new_slides.idx
            FROM UNNEST($1::uuid[], $2::int[]) AS new_slides(id, idx)
            WHERE old_slides.id = new_slides.id
        "#,
        &uuids,
        &indexes
    )
    .execute(&app_state.pool)
    .await;

    if let Err(e) = sort_result {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string()));
    }

    let all_items = get_all_slideshows_from_database(&app_state).await?;
    Ok(all_items)
}

#[axum::debug_handler]
pub async fn get_all_slideshows(
    State(app_state): State<AppState>,
) -> Result<(StatusCode, Json<Vec<SlideshowSchema>>), (StatusCode, String)> {
    let all_items = get_all_slideshows_from_database(&app_state).await?;
    Ok(all_items)
}

pub async fn get_all_slideshows_from_database(
    app_state: &AppState,
) -> Result<(StatusCode, Json<Vec<SlideshowSchema>>), (StatusCode, String)> {
    match sqlx::query_as!(SlideshowSchema, "SELECT * FROM slideshow ORDER BY idx",)
        .fetch_all(&app_state.pool)
        .await
    {
        Ok(mut data) => {
            let url_prefix = "https://cdn.dansansouci.com/";
            for image_metadata in data.iter_mut() {
                image_metadata.img_md = format!("{}{}", url_prefix, image_metadata.img_md);
                image_metadata.img_vt = format!("{}{}", url_prefix, image_metadata.img_vt);

                if let Some(img_lg_unwrapped) = &image_metadata.img_lg {
                    image_metadata.img_lg = Some(format!("{}{}", url_prefix, img_lg_unwrapped));
                }

                if let Some(img_xl_unwrapped) = &image_metadata.img_xl {
                    image_metadata.img_xl = Some(format!("{}{}", url_prefix, img_xl_unwrapped));
                }
            }

            Ok((StatusCode::OK, Json(data)))
        }
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}
