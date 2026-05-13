use crate::{extractors::jwt::AuthUser, models::_entities::users, views::auth::CurrentResponse};
use axum::extract::FromRequestParts;
use axum::http::{header::AUTHORIZATION, request::Parts};
use loco_rs::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub struct InternalApiKey;

impl<S> FromRequestParts<S> for InternalApiKey
where
    S: Send + Sync,
{
    type Rejection = Error;
    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Error> {
        let expected = std::env::var("INTERNAL_API_KEY").map_err(|_| Error::InternalServerError)?;
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .ok_or_else(|| Error::Unauthorized("missing or invalid bearer token".into()))?;
        if token != expected {
            return Err(Error::Unauthorized("invalid api secret".into()));
        }
        Ok(InternalApiKey)
    }
}

pub static EMAIL_DOMAIN_RE: OnceLock<Regex> = OnceLock::new();

#[derive(Debug, Deserialize, Serialize)]
pub struct ForgotParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ResetParams {
    pub token: String,
    pub password: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MagicLinkParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ResendVerificationParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RegisterParams {
    pub email: String,
    pub name: String,
}

/// Returns the current user, creating them in the DB on first login (lazy upsert)
#[debug_handler]
async fn current(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    let user = users::Model::find_by_oauth_id(
        &ctx.db,
        &auth.user_id, // ST's user ID, from the JWT sub
    )
    .await?;
    format::json(CurrentResponse::new(&user))
}
#[debug_handler]
async fn register(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Json(params): Json<RegisterParams>,
) -> Result<Response> {
    let user = users::Model::create_by_oauth(&ctx.db, &auth.user_id, &params).await?;
    format::json(CurrentResponse::new(&user))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/auth")
        .add("/current", get(current))
        .add("/register", post(register))
}
