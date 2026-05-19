use axum::{extract::FromRequestParts, http::request::Parts};
use jsonwebtoken::{decode, decode_header, jwk::JwkSet, Algorithm, DecodingKey, Validation};
use loco_openapi::prelude::*;
use loco_rs::errors::Error;
use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

static JWKS: OnceCell<RwLock<JwkSet>> = OnceCell::new();

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub email: Option<String>, // Option because social/passwordless JWTs may not include it
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct AuthUser {
    pub user_id: String,
}

async fn jwks() -> &'static RwLock<JwkSet> {
    JWKS.get_or_init(|| RwLock::new(JwkSet { keys: vec![] }))
}

async fn decoding_key(kid: &str) -> Result<DecodingKey, Error> {
    // try cache
    if let Some(jwk) = jwks().await.read().await.find(kid) {
        return DecodingKey::from_jwk(jwk).map_err(|_| Error::Unauthorized("bad jwk".into()));
    }
    // cache miss — refresh
    let url = std::env::var("ST_CORE_URL")?;
    let fresh: JwkSet = reqwest::get(format!("{url}/.well-known/jwks.json"))
        .await
        .map_err(|_| Error::InternalServerError)?
        .json()
        .await
        .map_err(|_| Error::InternalServerError)?;

    let key = fresh
        .find(kid)
        .ok_or(Error::Unauthorized("unknown kid".into()))
        .and_then(|jwk| {
            DecodingKey::from_jwk(jwk).map_err(|_| Error::Unauthorized("bad jwk".into()))
        })?;

    *jwks().await.write().await = fresh;
    Ok(key)
}

impl<S: Send + Sync> FromRequestParts<S> for AuthUser {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Error> {
        let token = parts
            .headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(Error::Unauthorized("missing token".into()))?;

        let kid = decode_header(token)
            .map_err(|_| Error::Unauthorized("bad header".into()))?
            .kid
            .ok_or(Error::Unauthorized("missing kid".into()))?;

        let key = decoding_key(&kid).await?;
        let claims = decode::<Claims>(token, &key, &Validation::new(Algorithm::RS256))
            .map_err(|_| Error::Unauthorized("invalid token".into()))?
            .claims;
        Ok(AuthUser {
            user_id: claims.sub,
        })
    }
}
