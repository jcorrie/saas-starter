use crate::{
    extractors::jwt::AuthUser, models::_entities::users, models::users::UserType,
    views::auth::CurrentResponse,
};
use axum::extract::FromRequestParts;
use axum::http::{header::AUTHORIZATION, request::Parts};
use loco_openapi::prelude::utoipa::IntoParams;
use loco_rs::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

use loco_openapi::prelude::*;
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
pub struct MagicLinkParams {
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, IntoParams)]
pub struct RegisterParams {
    pub email: String,
    pub name: String,
    pub user_type: UserType,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CheckUserExistsParams {
    pub oauth_id: String,
}

/// Returns the current user.
#[utoipa::path(
    get,
    path = "/api/auth/current",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "Current user", body = CurrentResponse),
        (status = 401, description = "Unauthorized")
    )
)]
#[debug_handler]
async fn current(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    let user = users::Model::find_by_oauth_id(&ctx.db, &auth.user_id).await?;
    format::json(CurrentResponse::new(&user))
}

#[utoipa::path(
    post,
    path = "/api/auth/register",
    security(
        ("bearer_auth" = [])
    ),
    request_body = RegisterParams,
    responses(
        (status = 200, description = "Local user created", body = CurrentResponse),
        (status = 401, description = "Unauthorized")
    )
)]
#[debug_handler]
async fn register(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Json(params): Json<RegisterParams>,
) -> Result<Response> {
    let user = users::Model::create_by_oauth(&ctx.db, &auth.user_id, &params, None).await?;
    format::json(CurrentResponse::new(&user))
}

/// Check whether the user currently exists.
#[utoipa::path(
    get,
    path = "/api/auth/user_exists",
    params(CheckUserExistsParams),
    responses(
        (status = 200, description = "Check if user exists", body = bool),
    ),
)]
#[debug_handler]
async fn user_exists(
    State(ctx): State<AppContext>,
    Query(params): Query<CheckUserExistsParams>,
) -> Result<Response> {
    let user = users::Model::find_by_oauth_id(&ctx.db, &params.oauth_id).await;
    let user_exists = match user {
        Ok(_) => true,
        Err(_) => false,
    };
    format::json(user_exists)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/auth")
        .add("/current", openapi(get(current), routes!(current)))
        .add("/register", openapi(post(register), routes!(register)))
        .add(
            "/user_exists",
            openapi(get(user_exists), routes!(user_exists)),
        )
}
