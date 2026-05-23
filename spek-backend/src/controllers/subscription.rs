#![allow(clippy::missing_errors_doc)]
#![allow(clippy::unnecessary_struct_initialization)]
#![allow(clippy::unused_async)]
use loco_rs::prelude::*;

use loco_openapi::prelude::*;
use serde::{Deserialize, Serialize};

use crate::extractors::jwt::AuthUser;
use crate::models::_entities::subscriptions::{ActiveModel, Entity, Model};
use crate::models::_entities::users::Model as UsersModel;
use crate::models::subscriptions::{fetch_stripe_period_end, SubscriptionType};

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

fn stripe_client() -> Result<stripe::Client> {
    let key = std::env::var("STRIPE_SECRET_KEY").map_err(|_| Error::InternalServerError)?;
    Ok(stripe::Client::new(key))
}

async fn create_stripe_customer(
    client: &stripe::Client,
    email: &str,
    name: &str,
) -> Result<String> {
    let customer = stripe_core::customer::CreateCustomer::new()
        .email(email)
        .name(name)
        .send(client)
        .await
        .map_err(|_| Error::InternalServerError)?;
    Ok(String::from(customer.id))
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
    let mut subs = user.find_related(Entity).all(&ctx.db).await?;

    // Lazy-sync expiry_date from Stripe for any subscription that's missing it
    if let Ok(stripe_key) = std::env::var("STRIPE_SECRET_KEY") {
        for sub in &mut subs {
            if sub.expiry_date.is_none() {
                if let Some(ref stripe_sub_id) = sub.stripe_subscription_id.clone() {
                    if let Some(expiry) = fetch_stripe_period_end(&stripe_key, stripe_sub_id).await
                    {
                        let mut active = sub.clone().into_active_model();
                        active.expiry_date = Set(Some(expiry));
                        if let Ok(updated) = active.update(&ctx.db).await {
                            sub.expiry_date = updated.expiry_date;
                        }
                    }
                }
            }
        }
    }

    format::json(subs)
}

// Kept for internal/admin use but not exposed in routes.
#[allow(dead_code)]
async fn add(State(ctx): State<AppContext>, Json(params): Json<Params>) -> Result<Response> {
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

#[derive(Serialize)]
struct CheckoutResponse {
    url: String,
}

#[debug_handler]
pub async fn checkout(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    let client = stripe_client()?;
    let frontend_url = std::env::var("PUBLIC_FRONTEND_URL")
        .unwrap_or_else(|_| "http://localhost:3000".to_string());

    let user = UsersModel::find_by_oauth_id(&ctx.db, &auth.user_id).await?;

    let existing = user.find_related(Entity).all(&ctx.db).await?;
    if existing.iter().any(|s| {
        s.subscription_type == SubscriptionType::Premium.as_str()
            && (!s.has_been_cancelled
                || s.expiry_date
                    .map(|d| d > chrono::Utc::now().date_naive())
                    .unwrap_or(false))
    }) {
        return Err(Error::BadRequest(
            "Already have an active Premium subscription".to_string(),
        ));
    }

    let customer_id = match user.stripe_customer_id.clone() {
        Some(id) => id,
        None => {
            let id = create_stripe_customer(&client, &user.email, &user.name).await?;
            let mut active = user.into_active_model();
            active.stripe_customer_id = Set(Some(id.clone()));
            active.update(&ctx.db).await?;
            id
        }
    };

    let product_id =
        std::env::var("STRIPE_PREMIUM_PRODUCT_ID").map_err(|_| Error::InternalServerError)?;

    // Resolve the active price for this product from Stripe
    let prices = stripe_product::price::ListPrice::new()
        .active(true)
        .product(product_id)
        .limit(1)
        .send(&client)
        .await
        .map_err(|_| Error::InternalServerError)?;

    let price_id = prices
        .data
        .first()
        .ok_or(Error::InternalServerError)?
        .id
        .to_string();

    let success_url = format!("{}/account?checkout=success", frontend_url);
    let cancel_url = format!("{}/account", frontend_url);

    let line_item = stripe_checkout::checkout_session::CreateCheckoutSessionLineItems {
        price: Some(price_id),
        quantity: Some(1u64),
        ..Default::default()
    };

    let session = stripe_checkout::checkout_session::CreateCheckoutSession::new()
        .mode(stripe_checkout::CheckoutSessionMode::Subscription)
        .customer(customer_id)
        .success_url(success_url)
        .cancel_url(cancel_url)
        .line_items(vec![line_item])
        .send(&client)
        .await
        .map_err(|_| Error::InternalServerError)?;

    let url = session.url.ok_or(Error::InternalServerError)?;

    format::json(CheckoutResponse { url })
}

fn period_end_from_sub(sub: &stripe_billing::Subscription) -> Option<chrono::NaiveDate> {
    let ts = sub.items.data.first()?.current_period_end;
    chrono::NaiveDateTime::from_timestamp_opt(ts, 0).map(|ndt| ndt.date())
}

#[debug_handler]
pub async fn cancel(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    let client = stripe_client()?;

    let user = UsersModel::find_by_oauth_id(&ctx.db, &auth.user_id).await?;
    let subs = user.find_related(Entity).all(&ctx.db).await?;

    let sub = subs
        .into_iter()
        .find(|s| {
            s.subscription_type == SubscriptionType::Premium.as_str() && !s.has_been_cancelled
        })
        .ok_or(Error::NotFound)?;

    let stripe_sub_id = sub.stripe_subscription_id.clone().ok_or(Error::NotFound)?;

    // Cancel at period end so the user keeps access until the billing cycle expires
    let stripe_sub = stripe_billing::subscription::UpdateSubscription::new(stripe_sub_id)
        .cancel_at_period_end(true)
        .send(&client)
        .await
        .map_err(|_| Error::InternalServerError)?;

    let expiry_date = period_end_from_sub(&stripe_sub);

    let mut active = sub.into_active_model();
    active.has_been_cancelled = Set(true);
    active.expiry_date = Set(expiry_date);
    active.update(&ctx.db).await?;

    format::empty()
}

#[debug_handler]
pub async fn reactivate(auth: AuthUser, State(ctx): State<AppContext>) -> Result<Response> {
    let client = stripe_client()?;

    let user = UsersModel::find_by_oauth_id(&ctx.db, &auth.user_id).await?;
    let subs = user.find_related(Entity).all(&ctx.db).await?;

    let sub = subs
        .into_iter()
        .find(|s| s.subscription_type == SubscriptionType::Premium.as_str() && s.has_been_cancelled)
        .ok_or(Error::NotFound)?;

    let stripe_sub_id = sub.stripe_subscription_id.clone().ok_or(Error::NotFound)?;

    let stripe_sub = stripe_billing::subscription::UpdateSubscription::new(stripe_sub_id)
        .cancel_at_period_end(false)
        .send(&client)
        .await
        .map_err(|_| Error::InternalServerError)?;

    let expiry_date = period_end_from_sub(&stripe_sub);

    let mut active = sub.into_active_model();
    active.has_been_cancelled = Set(false);
    active.expiry_date = Set(expiry_date);
    active.update(&ctx.db).await?;

    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/subscriptions/")
        .add("/", openapi(get(list), routes!(list)))
        .add("checkout", post(checkout))
        .add("cancel", post(cancel))
        .add("reactivate", post(reactivate))
        .add("{id}", get(get_one))
        .add("{id}", delete(remove))
        .add("{id}", put(update))
        .add("{id}", patch(update))
}
