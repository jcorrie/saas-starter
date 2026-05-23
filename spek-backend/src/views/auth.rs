use crate::models::_entities::users;
use chrono::{DateTime, FixedOffset};
use loco_openapi::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub pid: String,
    pub name: String,
    pub is_verified: bool,
}

impl LoginResponse {
    #[must_use]
    pub fn new(user: &users::Model, token: &String) -> Self {
        Self {
            token: token.to_string(),
            pid: user.pid.to_string(),
            name: user.name.clone(),
            is_verified: user.email_verified_at.is_some(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct CurrentResponse {
    pub id: i32,
    pub oauth_id: String,
    pub name: String,
    pub email: String,
    pub user_type: String,
    pub created_at: DateTime<FixedOffset>,
}

impl CurrentResponse {
    #[must_use]
    pub fn new(user: &users::Model) -> Self {
        Self {
            id: user.id,
            oauth_id: user.oauth_id.clone(),
            name: user.name.clone(),
            email: user.email.clone(),
            user_type: user.user_type.clone(),
            created_at: user.created_at.clone(),
        }
    }
}
