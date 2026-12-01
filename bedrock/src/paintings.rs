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
use crate::datatypes::ImageType::Painting;
use crate::datatypes::Size::{Lg, Md, Vt, Xl};
use crate::datatypes::{CategorySchema, PaintingSchema, Size, SlideshowSchema};
use crate::image_processing::process_images;

pub fn build_routes_paintings() -> Router<AppState> {
    Router::new()
        .route("/paintings/{category_id}", get(get_paintings_by_category_id).post(post_painting))
        .route("/painting/{category_id}/{id}", patch(patch_painting).delete(delete_painting))
        .route("/paintings-sort/{category_id}", patch(sort_paintings))
}

#[axum::debug_handler]
pub async fn patch_painting(
    State(app_state): State<AppState>,
    Path((category_id, id)): Path<(Uuid, Uuid)>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Vec<PaintingSchema>>), (StatusCode, String)> {
    let image_metadata = Arc::new(Mutex::new(ImageMetadata::default()));
    let mut img: Option<DynamicImage> = None;
    let mut name: Option<String> = None;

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
            "name" => match field.text().await {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        name = Some(text);
                    }
                }
                Err(e) => {
                    return Err((StatusCode::BAD_REQUEST, "Name is required".into()));
                }
            },
            "medium" => match field.text().await {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        let mut lock = image_metadata.lock().await;
                        lock.medium = Some(text)
                    }
                }
                Err(e) => {
                    return Err((StatusCode::BAD_REQUEST, "Name is required".into()));
                }
            },
            "dimensions" => match field.text().await {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        let mut lock = image_metadata.lock().await;
                        lock.dimensions = Some(text)
                    }
                }
                Err(e) => {
                    return Err((StatusCode::BAD_REQUEST, "Name is required".into()));
                }
            },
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

        // Convert img_md data to options
        let (img_md, img_md_width, img_md_height) = if image_metadata.img_md.is_empty() {
            (
                Some(image_metadata.img_md.clone()),
                Some(image_metadata.img_md_width),
                Some(image_metadata.img_md_height),
            )
        } else {
            (None, None, None)
        };

        let query_result = sqlx::query_as!(
            PaintingSchema,
            r#"
                UPDATE paintings 
                SET
                    name            = COALESCE($2, name),
                    medium          = COALESCE($3, medium),
                    dimensions      = COALESCE($4, dimensions),
                    img_md          = COALESCE($5, img_md),
                    img_md_width    = COALESCE($6, img_md_width),
                    img_md_height   = COALESCE($7, img_md_height),
                    img_lg          = COALESCE($8, img_lg),
                    img_lg_width    = COALESCE($9, img_lg_width),
                    img_lg_height   = COALESCE($10, img_lg_height),
                    img_xl          = COALESCE($11, img_xl),
                    img_xl_width    = COALESCE($12, img_xl_width),
                    img_xl_height   = COALESCE($13, img_xl_height)

                WHERE id = $1
            "#,
            &id,
            name,
            image_metadata.medium,
            image_metadata.dimensions,
            img_md,
            img_md_width,
            img_md_height,
            image_metadata.img_lg,
            image_metadata.img_lg_width,
            image_metadata.img_lg_height,
            image_metadata.img_xl,
            image_metadata.img_xl_width,
            image_metadata.img_xl_height,
        )
        .execute(&app_state.pool)
        .await;

        if let Err(e) = query_result {
            Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Database Error: {e}")))
        } else {
            let all_items = get_all_paintings_by_category_id(&app_state, &category_id).await?;
            Ok(all_items)
        }
    } else {
        Err((StatusCode::BAD_REQUEST, "Image is required".into()))
    }
}

#[axum::debug_handler]
pub async fn delete_painting(
    State(app_state): State<AppState>,
    Path((category_id, id)): Path<(Uuid, Uuid)>,
) -> Result<(StatusCode, Json<Vec<PaintingSchema>>), (StatusCode, String)> {
    let query_result = sqlx::query_as!(
        PaintingSchema,
        r#"
            DELETE FROM paintings
            WHERE id = $1
        "#,
        id,
    )
    .execute(&app_state.pool)
    .await;

    if let Err(e) = query_result {
        Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Database Error: {e}")))
    } else {
        let all_items = get_all_paintings_by_category_id(&app_state, &category_id).await?;
        Ok(all_items)
    }
}

#[axum::debug_handler]
pub async fn sort_paintings(
    State(app_state): State<AppState>,
    Path(category_id): Path<Uuid>,
    Json(uuids): Json<Vec<Uuid>>,
) -> impl IntoResponse {
    if uuids.is_empty() {
        return Err((StatusCode::BAD_REQUEST, String::from("Empty array")));
    }
    let indexes: Vec<i32> = (0..uuids.len()).map(|num| num as i32).collect();
    let sort_result = sqlx::query_as!(
        PaintingSchema,
        r#"
            UPDATE paintings as old_paints
            SET
                idx = new_paints.idx
            FROM UNNEST($1::uuid[], $2::int[]) AS new_paints(id, idx)
            WHERE old_paints.id = new_paints.id
        "#,
        &uuids,
        &indexes
    )
    .execute(&app_state.pool)
    .await;

    if let Err(e) = sort_result {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string()));
    }

    let all_items = get_all_paintings_by_category_id(&app_state, &category_id).await?;
    Ok(all_items)
}

#[axum::debug_handler]
pub async fn post_painting(
    State(app_state): State<AppState>,
    Path(category_id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Vec<PaintingSchema>>), (StatusCode, String)> {
    let image_metadata = Arc::new(Mutex::new(ImageMetadata::default()));
    let id = uuid::Uuid::new_v4();
    let mut name: Option<String> = None;

    {
        let mut lock = image_metadata.lock().await;
        lock.id = id;
        lock.image_type = Painting;
    }

    let mut img: Option<DynamicImage> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Multipart form error: {e}")))?
    {
        let field_name = field.name().unwrap_or_default().to_string();

        match field_name.as_str() {
            "name" => match field.text().await {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        name = Some(text);
                    }
                }
                Err(e) => {
                    return Err((StatusCode::BAD_REQUEST, "Name is required".into()));
                }
            },
            "idx" => match field.text().await {
                Ok(idx_text) => match idx_text.parse::<i32>() {
                    Ok(idx) => {
                        println!("we have an index: {}", idx);
                        let mut lock = image_metadata.lock().await;
                        lock.idx = idx;
                    }
                    Err(e) => {
                        return Err((StatusCode::BAD_REQUEST, format!("illegal idx value: {e}")));
                    }
                },
                Err(e) => {
                    return Err((StatusCode::BAD_REQUEST, format!("Multipart form error: {e}")));
                }
            },
            "medium" => match field.text().await {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        println!("we have a medium: {}", text);
                        let mut lock = image_metadata.lock().await;
                        lock.medium = Some(text);
                    }
                }
                Err(e) => {
                    return Err((StatusCode::BAD_REQUEST, format!("Illegal medium field: {e}")));
                }
            },
            "dimensions" => match field.text().await {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        println!("we have dimensions: {}", text);
                        let mut lock = image_metadata.lock().await;
                        lock.dimensions = Some(text);
                    }
                }
                Err(e) => {
                    return Err((StatusCode::BAD_REQUEST, format!("Illegal dimensions field: {e}")));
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

    if let Some(img) = img
        && let Some(name) = name
    {
        process_images(&app_state, &img, Arc::clone(&image_metadata)).await?;

        let painting = image_metadata.lock().await;

        let query_result = sqlx::query_as!(
            PaintingSchema,
            r#"
                INSERT INTO paintings (
                    id,
                    category_id,
                    name,
                    medium,
                    dimensions,
                    idx,
                    img_md,
                    img_md_width,
                    img_md_height,
                    img_lg,
                    img_lg_width,
                    img_lg_height,
                    img_xl,
                    img_xl_width,
                    img_xl_height
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            "#,
            painting.id,
            &category_id,
            name,
            painting.medium,
            painting.dimensions,
            painting.idx,
            painting.img_md,
            painting.img_md_width,
            painting.img_md_height,
            painting.img_lg,
            painting.img_lg_width,
            painting.img_lg_height,
            painting.img_xl,
            painting.img_xl_width,
            painting.img_xl_height,
        )
        .execute(&app_state.pool)
        .await;

        if let Err(e) = query_result {
            Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Database Error: {e}")))
        } else {
            let all_items = get_all_paintings_by_category_id(&app_state, &category_id).await?;
            Ok(all_items)
        }
    } else {
        Err((StatusCode::BAD_REQUEST, "Name and image are required".into()))
    }
}

#[axum::debug_handler]
pub async fn get_paintings_by_category_id(
    State(app_state): State<AppState>,
    Path(category_id): Path<Uuid>,
) -> Result<(StatusCode, Json<Vec<PaintingSchema>>), (StatusCode, String)> {
    let all_items = get_all_paintings_by_category_id(&app_state, &category_id).await?;
    Ok(all_items)
}

pub async fn get_all_paintings_by_category_id(
    app_state: &AppState,
    category_id: &Uuid,
) -> Result<(StatusCode, Json<Vec<PaintingSchema>>), (StatusCode, String)> {
    match sqlx::query_as!(
        PaintingSchema,
        r#"
            SELECT * FROM paintings 
            WHERE category_id = $1 
            ORDER BY idx
        "#,
        category_id
    )
    .fetch_all(&app_state.pool)
    .await
    {
        Ok(mut data) => {
            let url_prefix = "https://cdn.dansansouci.com/";
            for image_metadata in data.iter_mut() {
                image_metadata.img_md = format!("{}{}", url_prefix, image_metadata.img_md);
                // image_metadata.img_vt = format!("{}{}", url_prefix, image_metadata.img_vt);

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
