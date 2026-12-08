use super::{App, BAD, MISSING, Result, internal};
use axum::{Json, extract::{Path, State}, http::{StatusCode, header}};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageDecoder, codecs::jpeg::{JpegDecoder, JpegEncoder}};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use uuid::Uuid;

#[derive(Serialize, sqlx::FromRow)]
pub struct Portrait {
    id: String,
    guest: String,
    own: bool,
}

pub async fn gallery(app: &App, token: &str, event: i64) -> Result<Vec<Portrait>> {
    sqlx::query_as("SELECT p.id, i.guest, i.token=? AS own
        FROM portraits p JOIN invites i ON i.token=p.token
        WHERE i.event_id=? ORDER BY p.rowid")
        .bind(token).bind(event).fetch_all(&app.db).await.map_err(internal)
}

#[derive(Deserialize)]
pub struct Upload {
    consent: bool,
    jpeg: String,
}

pub async fn save(State(app): State<App>, Path(token): Path<String>, Json(upload): Json<Upload>) -> Result<StatusCode> {
    if !upload.consent || upload.jpeg.len() > 450_000 { return Err(BAD); }
    let invite = app.invitation(&token).await?;
    if invite.availability.is_none() { return Err(MISSING); }
    let bytes = STANDARD.decode(upload.jpeg).map_err(|_| BAD)?;
    let jpeg = tokio::task::spawn_blocking(move || normalize(bytes)).await.map_err(internal)??;
    sqlx::query("INSERT INTO portraits(token,id,jpeg) SELECT token,?,? FROM invites WHERE token=?
        ON CONFLICT(token) DO UPDATE SET jpeg=excluded.jpeg")
        .bind(Uuid::new_v4().simple().to_string()).bind(jpeg).bind(token)
        .execute(&app.db).await.map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

fn normalize(bytes: Vec<u8>) -> Result<Vec<u8>> {
    let decoder = JpegDecoder::new(Cursor::new(bytes)).map_err(|_| BAD)?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 || width > 720 || height > 720 { return Err(BAD); }
    let photo = image::DynamicImage::from_decoder(decoder).map_err(|_| BAD)?;
    let mut clean = Vec::new();
    JpegEncoder::new_with_quality(&mut clean, 84).encode_image(&photo).map_err(internal)?;
    Ok(clean)
}

pub async fn remove(State(app): State<App>, Path(token): Path<String>) -> Result<StatusCode> {
    sqlx::query("DELETE FROM portraits WHERE token=?").bind(token)
        .execute(&app.db).await.map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn photo(State(app): State<App>, Path((token, id)): Path<(String, String)>)
    -> Result<([(header::HeaderName, &'static str); 2], Vec<u8>)> {
    let jpeg = sqlx::query_scalar("SELECT p.jpeg FROM portraits p
        JOIN invites owner ON p.token=owner.token
        JOIN invites viewer ON viewer.event_id=owner.event_id
        WHERE viewer.token=? AND viewer.availability IS NOT NULL AND p.id=?")
        .bind(token).bind(id).fetch_optional(&app.db).await.map_err(internal)?.ok_or(MISSING)?;
    Ok(([(header::CONTENT_TYPE, "image/jpeg"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], jpeg))
}
