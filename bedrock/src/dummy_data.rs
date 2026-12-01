use anyhow::{Error, anyhow};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::AppState;
use crate::datatypes::{ImageMetadata, ImageType};
use crate::image_processing::process_images;

const CATEGORIES: [(&str, &str); 6] = [
    ("wildlife", "Wildlife"),
    ("day-of-the-dead", "Day of the Dead"),
    ("landscapes", "Landscapes & Cityscapes"),
    ("figurative-portraits", "Figurative & Portraits"),
    ("illustrations", "Illustrations"),
    ("book-art", "Book Art"),
];

const SLIDES: [&str; 3] = ["slideshow_001", "slideshow_002", "slideshow_003"];

#[derive(Deserialize)]
struct PaintingSeed {
    path: String,
    idx: i32,
    name: String,
    medium: String,
    category_id: usize,
}

pub async fn seed(app_state: &AppState) -> Result<(), Error> {
    let dummy_dir = std::env::var("DUMMY_DIR")?;

    clear_tables(app_state).await?;
    let category_ids = seed_categories(app_state, &dummy_dir).await?;
    seed_paintings(app_state, &dummy_dir, &category_ids).await?;
    seed_slideshow(app_state, &dummy_dir).await?;

    println!("seeding finished");
    Ok(())
}

async fn clear_tables(app_state: &AppState) -> Result<(), Error> {
    sqlx::query!("DELETE FROM categories").execute(&app_state.pool).await?;
    sqlx::query!("DELETE FROM slideshow").execute(&app_state.pool).await?;
    Ok(())
}

async fn seed_categories(app_state: &AppState, dummy_dir: &str) -> Result<Vec<Uuid>, Error> {
    let mut category_ids = Vec::new();

    for (idx, (filename, name)) in CATEGORIES.into_iter().enumerate() {
        println!("seeding category: {name}");
        let path = format!("{dummy_dir}/categories/{filename}.jpg");
        let category = process_seed_image(app_state, ImageType::Category, &path).await?;

        sqlx::query!(
            r#"
                INSERT INTO categories (
                    category_id,
                    idx,
                    name,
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
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            "#,
            category.id,
            idx as i32,
            name,
            category.img_md,
            category.img_md_width,
            category.img_md_height,
            category.img_lg,
            category.img_lg_width,
            category.img_lg_height,
            category.img_xl,
            category.img_xl_width,
            category.img_xl_height,
            category.img_vt,
            category.img_vt_width,
            category.img_vt_height,
        )
        .execute(&app_state.pool)
        .await?;

        category_ids.push(category.id);
    }

    Ok(category_ids)
}

async fn seed_paintings(app_state: &AppState, dummy_dir: &str, category_ids: &[Uuid]) -> Result<(), Error> {
    let file = tokio::fs::read_to_string("dummy_data/painting_descriptions.json").await?;
    let seeds: Vec<PaintingSeed> = serde_json::from_str(&file)?;

    for seed in seeds {
        println!("seeding painting: {}", seed.name);
        let category_id = category_ids
            .get(seed.category_id)
            .copied()
            .ok_or_else(|| anyhow!("unknown category_id {} for {}", seed.category_id, seed.name))?;
        let path = format!("{dummy_dir}{}", seed.path);
        let painting = process_seed_image(app_state, ImageType::Painting, &path).await?;

        sqlx::query!(
            r#"
                INSERT INTO paintings (
                    id,
                    category_id,
                    idx,
                    name,
                    medium,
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
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
            "#,
            painting.id,
            category_id,
            seed.idx,
            seed.name,
            seed.medium,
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
        .await?;
    }

    Ok(())
}

async fn seed_slideshow(app_state: &AppState, dummy_dir: &str) -> Result<(), Error> {
    for (idx, filename) in SLIDES.into_iter().enumerate() {
        println!("seeding slide: {filename}");
        let path = format!("{dummy_dir}/slideshow/{filename}.jpg");
        let slide = process_seed_image(app_state, ImageType::Slideshow, &path).await?;

        sqlx::query!(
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
            slide.id,
            idx as i32,
            slide.img_md,
            slide.img_md_width,
            slide.img_md_height,
            slide.img_lg,
            slide.img_lg_width,
            slide.img_lg_height,
            slide.img_xl,
            slide.img_xl_width,
            slide.img_xl_height,
            slide.img_vt,
            slide.img_vt_width,
            slide.img_vt_height,
        )
        .execute(&app_state.pool)
        .await?;
    }

    Ok(())
}

async fn process_seed_image(app_state: &AppState, image_type: ImageType, path: &str) -> Result<ImageMetadata, Error> {
    let img = image::ImageReader::open(path)?.decode()?;

    let image_metadata = Arc::new(Mutex::new(ImageMetadata {
        image_type,
        id: Uuid::new_v4(),
        ..Default::default()
    }));

    process_images(app_state, &img, Arc::clone(&image_metadata))
        .await
        .map_err(|(_, message)| anyhow!(message))?;

    let metadata = std::mem::take(&mut *image_metadata.lock().await);
    Ok(metadata)
}
