#![allow(clippy::missing_errors_doc)]
#![allow(clippy::unnecessary_struct_initialization)]
#![allow(clippy::unused_async)]
use loco_rs::prelude::*;

use loco_openapi::prelude::*;
use sea_orm::Related;
use serde::{Deserialize, Serialize};

use crate::extractors::jwt::AuthUser;

use crate::models::_entities::subscriptions::{ActiveModel, Entity, Model};

use crate::models::_entities::users::Model as UsersModel;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Params {
    pub subscription_type: String,
    pub expiry_date: Date,
    pub user_id: i32,
}

impl Params {
    fn update(&self, item: &mut ActiveModel) {
        item.subscription_type = Set(self.subscription_type.clone());
        item.expiry_date = Set(Some(self.expiry_date));
        item.user_id = Set(self.user_id);
    }
}

async fn load_item(ctx: &AppContext, id: i32) -> Result<Model> {
    let item = Entity::find_by_id(id).one(&ctx.db).await?;
    item.ok_or_else(|| Error::NotFound)
}

//// List available
#[utoipa::path(
    get,
    path = "/api/subscriptions",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "List available subscriptions", body = bool),
    ),
)]
#[debug_handler]
pub async fn list(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    let user = UsersModel::find_by_oauth_id(&ctx.db, &auth.user_id).await?;
    let owned_subscriptions = user.find_related(Entity).all(&ctx.db).await?;
    format::json(owned_subscriptions)
}

#[debug_handler]
pub async fn add(State(ctx): State<AppContext>, Json(params): Json<Params>) -> Result<Response> {
    let mut item = ActiveModel {
        ..Default::default()
    };
    params.update(&mut item);
    let item = item.insert(&ctx.db).await?;
    format::json(item)
}

#[debug_handler]
pub async fn update(
    Path(id): Path<i32>,
    State(ctx): State<AppContext>,
    Json(params): Json<Params>,
) -> Result<Response> {
    let item = load_item(&ctx, id).await?;
    let mut item = item.into_active_model();
    params.update(&mut item);
    let item = item.update(&ctx.db).await?;
    format::json(item)
}

#[debug_handler]
pub async fn remove(Path(id): Path<i32>, State(ctx): State<AppContext>) -> Result<Response> {
    load_item(&ctx, id).await?.delete(&ctx.db).await?;
    format::empty()
}

#[debug_handler]
pub async fn get_one(Path(id): Path<i32>, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(load_item(&ctx, id).await?)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/subscriptions/")
        .add("/", openapi(get(list), routes!(list)))
        .add("/", post(add))
        .add("{id}", get(get_one))
        .add("{id}", delete(remove))
        .add("{id}", put(update))
        .add("{id}", patch(update))
}
