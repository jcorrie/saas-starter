use crate::{
    extractors::jwt::AuthUser,
    models::_entities::{subscriptions, users},
    models::users::UserType,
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

/// Register new user.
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

/// Delete user.
#[utoipa::path(
    delete,
    path = "/api/auth/",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "User deleted.", body = bool),
    ),
)]
#[debug_handler]
async fn delete_user(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    let user = users::Model::find_by_oauth_id(&ctx.db, &auth.user_id).await?;

    // Cancel any active Stripe subscription before deleting the user
    if let Ok(stripe_key) = std::env::var("STRIPE_SECRET_KEY") {
        let subs = subscriptions::Entity::find()
            .filter(subscriptions::Column::UserId.eq(user.id))
            .all(&ctx.db)
            .await
            .unwrap_or_default();

        let client = stripe::Client::new(stripe_key);
        for sub in subs {
            if let Some(stripe_sub_id) = sub.stripe_subscription_id {
                let _ = stripe_billing::subscription::CancelSubscription::new(stripe_sub_id)
                    .send(&client)
                    .await;
            }
        }
    }

    users::Entity::delete_by_id(user.id).exec(&ctx.db).await?;
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/auth")
        .add("/", openapi(delete(delete_user), routes!(delete_user)))
        .add("/current", openapi(get(current), routes!(current)))
        .add("/register", openapi(post(register), routes!(register)))
        .add(
            "/user_exists",
            openapi(get(user_exists), routes!(user_exists)),
        )
}
