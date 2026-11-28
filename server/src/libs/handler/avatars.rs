use std::{io::Cursor, path::PathBuf};

use axum::{
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{Response, StatusCode, header},
};
use image::{ImageFormat, ImageReader, Limits};
use serde::Deserialize;
use tokio::{fs, io::AsyncWriteExt};
use uuid::Uuid;

use crate::libs::{
    db,
    models::{app_state::AppState, misc::AuthenticatedUser},
};

const MAX_PICTURE_BYTES: usize = 5 * 1024 * 1024;

#[derive(Deserialize)]
pub struct PictureVersionQuery {
    v: i64,
}

fn validate_picture_version(current: i64, requested: i64) -> Result<(), StatusCode> {
    if current == requested {
        Ok(())
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum PictureError {
    TooLarge,
    InvalidImage,
}

fn normalize_image(data: &[u8]) -> Result<Vec<u8>, PictureError> {
    if data.len() > MAX_PICTURE_BYTES {
        return Err(PictureError::TooLarge);
    }

    let mut reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .map_err(|_| PictureError::InvalidImage)?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP)
    ) {
        return Err(PictureError::InvalidImage);
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);

    let image = reader.decode().map_err(|_| PictureError::InvalidImage)?;
    let thumbnail = image.thumbnail(512, 512);
    let mut output = Cursor::new(Vec::new());
    thumbnail
        .write_to(&mut output, ImageFormat::WebP)
        .map_err(|_| PictureError::InvalidImage)?;
    Ok(output.into_inner())
}

fn picture_path(key: &str) -> Result<PathBuf, StatusCode> {
    let key = Uuid::parse_str(key).map_err(|_| StatusCode::NOT_FOUND)?;
    Ok(PathBuf::from("data/pictures").join(format!("{key}.webp")))
}

async fn authorize_chat_member(
    chat_id: Uuid,
    user_id: Uuid,
    pool: sqlx::SqlitePool,
) -> Result<(), StatusCode> {
    match db::chats::is_user_in_chat(chat_id, user_id, pool).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(StatusCode::FORBIDDEN),
        Err(error) => Err(crate::libs::error::db_err(error)),
    }
}

async fn multipart_picture(mut multipart: Multipart) -> Result<Vec<u8>, StatusCode> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?
    {
        if field.name() != Some("file") {
            continue;
        }
        let bytes = field.bytes().await.map_err(|_| StatusCode::BAD_REQUEST)?;
        return normalize_image(&bytes).map_err(|error| match error {
            PictureError::TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            PictureError::InvalidImage => StatusCode::BAD_REQUEST,
        });
    }
    Err(StatusCode::BAD_REQUEST)
}

async fn write_picture(key: Uuid, bytes: &[u8]) -> Result<(), StatusCode> {
    let directory = PathBuf::from("data/pictures");
    fs::create_dir_all(&directory)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let path = directory.join(format!("{key}.webp"));
    let mut file = fs::File::create(path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    file.write_all(bytes)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn remove_picture_file(key: Option<String>) {
    if let Some(key) = key {
        if let Ok(path) = picture_path(&key) {
            if let Err(error) = fs::remove_file(path).await {
                if error.kind() != std::io::ErrorKind::NotFound {
                    tracing::warn!(%error, "Failed to remove replaced picture file");
                }
            }
        }
    }
}

fn picture_response(bytes: Vec<u8>, cache_control: &'static str) -> Response<Body> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/webp")
        .header(header::CACHE_CONTROL, cache_control)
        .body(Body::from(bytes))
        .expect("static picture response headers are valid")
}

pub async fn upload_profile_picture(
    user: AuthenticatedUser,
    State(state): State<AppState>,
    multipart: Multipart,
) -> Result<axum::Json<serde_json::Value>, StatusCode> {
    let bytes = multipart_picture(multipart).await?;
    let previous = db::user::user_get_by_id(user.id, state.db.clone())
        .await
        .map_err(crate::libs::error::db_err)?
        .avatar_key;
    let key = Uuid::now_v7();
    write_picture(key, &bytes).await?;
    let version =
        match db::user::user_set_picture(user.id, Some(&key.to_string()), state.db.clone()).await {
            Ok(version) => version,
            Err(error) => {
                remove_picture_file(Some(key.to_string())).await;
                return Err(crate::libs::error::db_err(error));
            }
        };
    remove_picture_file(previous).await;
    Ok(axum::Json(
        serde_json::json!({ "avatar_key": key, "avatar_v": version }),
    ))
}

pub async fn remove_profile_picture(
    user: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    let previous = db::user::user_get_by_id(user.id, state.db.clone())
        .await
        .map_err(crate::libs::error::db_err)?
        .avatar_key;
    db::user::user_set_picture(user.id, None, state.db.clone())
        .await
        .map_err(crate::libs::error::db_err)?;
    remove_picture_file(previous).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn read_picture(
    key: String,
    cache_control: &'static str,
) -> Result<Response<Body>, StatusCode> {
    let bytes = fs::read(picture_path(&key)?).await.map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            StatusCode::NOT_FOUND
        } else {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    })?;
    Ok(picture_response(bytes, cache_control))
}

pub async fn get_profile_picture(
    user: AuthenticatedUser,
    Query(query): Query<PictureVersionQuery>,
    State(state): State<AppState>,
) -> Result<Response<Body>, StatusCode> {
    let profile = db::user::user_get_by_id(user.id, state.db)
        .await
        .map_err(crate::libs::error::db_err)?;
    validate_picture_version(profile.avatar_v, query.v)?;
    read_picture(profile.avatar_key.ok_or(StatusCode::NOT_FOUND)?, "no-store").await
}

pub async fn get_user_picture(
    _user: AuthenticatedUser,
    Path(user_id): Path<Uuid>,
    Query(query): Query<PictureVersionQuery>,
    State(state): State<AppState>,
) -> Result<Response<Body>, StatusCode> {
    let profile = db::user::user_get_by_id(user_id, state.db)
        .await
        .map_err(crate::libs::error::db_err)?;
    validate_picture_version(profile.avatar_v, query.v)?;
    read_picture(
        profile.avatar_key.ok_or(StatusCode::NOT_FOUND)?,
        "private, max-age=31536000, immutable",
    )
    .await
}

pub async fn upload_chat_picture(
    user: AuthenticatedUser,
    Path(chat_id): Path<Uuid>,
    State(state): State<AppState>,
    multipart: Multipart,
) -> Result<axum::Json<serde_json::Value>, StatusCode> {
    authorize_chat_member(chat_id, user.id, state.db.clone()).await?;
    let bytes = multipart_picture(multipart).await?;
    let previous = db::chats::chat_get(chat_id, state.db.clone())
        .await
        .map_err(crate::libs::error::db_err)?
        .chat_picture_key;
    let key = Uuid::now_v7();
    write_picture(key, &bytes).await?;
    let version = match db::chats::chat_set_picture(
        chat_id,
        Some(&key.to_string()),
        state.db.clone(),
    )
    .await
    {
        Ok(version) => version,
        Err(error) => {
            remove_picture_file(Some(key.to_string())).await;
            return Err(crate::libs::error::db_err(error));
        }
    };
    remove_picture_file(previous).await;
    Ok(axum::Json(
        serde_json::json!({ "chat_picture_key": key, "chat_picture_v": version }),
    ))
}

pub async fn remove_chat_picture(
    user: AuthenticatedUser,
    Path(chat_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    authorize_chat_member(chat_id, user.id, state.db.clone()).await?;
    let previous = db::chats::chat_get(chat_id, state.db.clone())
        .await
        .map_err(crate::libs::error::db_err)?
        .chat_picture_key;
    db::chats::chat_set_picture(chat_id, None, state.db.clone())
        .await
        .map_err(crate::libs::error::db_err)?;
    remove_picture_file(previous).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_chat_picture(
    user: AuthenticatedUser,
    Path(chat_id): Path<Uuid>,
    Query(query): Query<PictureVersionQuery>,
    State(state): State<AppState>,
) -> Result<Response<Body>, StatusCode> {
    authorize_chat_member(chat_id, user.id, state.db.clone()).await?;
    let chat = db::chats::chat_get(chat_id, state.db.clone())
        .await
        .map_err(crate::libs::error::db_err)?;
    validate_picture_version(chat.chat_picture_v, query.v)?;
    read_picture(
        chat.chat_picture_key.ok_or(StatusCode::NOT_FOUND)?,
        "private, no-store",
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::{PictureError, authorize_chat_member, normalize_image, validate_picture_version};
    use crate::libs::db::{chats::chat_create, setup::setup};
    use axum::http::StatusCode;
    use sqlx::sqlite::SqlitePoolOptions;
    use uuid::Uuid;

    #[test]
    fn cached_picture_versions_must_match_current_metadata() {
        assert_eq!(validate_picture_version(4, 4), Ok(()));
        assert_eq!(validate_picture_version(5, 4), Err(StatusCode::NOT_FOUND));
    }

    #[test]
    fn picture_upload_rejects_non_image_bytes() {
        assert!(matches!(
            normalize_image(b"not an image"),
            Err(PictureError::InvalidImage)
        ));
    }

    #[test]
    fn picture_upload_rejects_oversized_data() {
        let data = vec![0; 5 * 1024 * 1024 + 1];
        assert!(matches!(
            normalize_image(&data),
            Err(PictureError::TooLarge)
        ));
    }

    #[tokio::test]
    async fn chat_picture_access_is_denied_for_non_members() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        setup(pool.clone()).await;
        let chat_id = chat_create("Private Chat", "", pool.clone()).await.unwrap();
        let outsider_id = Uuid::now_v7();

        assert_eq!(
            authorize_chat_member(chat_id, outsider_id, pool).await,
            Err(StatusCode::FORBIDDEN)
        );
    }
}
