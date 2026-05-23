use axum::{body::Bytes, http::HeaderMap};
use loco_rs::prelude::*;
use sea_orm::QueryFilter;
use stripe_webhook::{EventObject, Webhook};

use crate::models::_entities::{subscriptions, users};
use crate::models::subscriptions::{fetch_stripe_period_end, SubscriptionType};

async fn handle_checkout_completed(ctx: &AppContext, session: &stripe_checkout::CheckoutSession) -> Result<()> {
    let customer_id = match &session.customer {
        Some(c) => c.id().to_string(),
        None => return Ok(()),
    };
    let subscription_id = match &session.subscription {
        Some(s) => s.id().to_string(),
        None => return Ok(()),
    };

    let expiry_date = if let Ok(key) = std::env::var("STRIPE_SECRET_KEY") {
        fetch_stripe_period_end(&key, &subscription_id).await
    } else {
        None
    };

    let user = users::Entity::find()
        .filter(users::Column::StripeCustomerId.eq(&customer_id))
        .one(&ctx.db)
        .await?
        .ok_or(Error::NotFound)?;

    let sub = subscriptions::Entity::find()
        .filter(subscriptions::Column::UserId.eq(user.id))
        .one(&ctx.db)
        .await?
        .ok_or(Error::NotFound)?;

    let mut active = sub.into_active_model();
    active.subscription_type = Set(SubscriptionType::Premium.as_str().to_string());
    active.stripe_subscription_id = Set(Some(subscription_id));
    active.has_been_cancelled = Set(false);
    active.expiry_date = Set(expiry_date);
    active.update(&ctx.db).await?;

    Ok(())
}

async fn handle_subscription_deleted(ctx: &AppContext, stripe_sub: &stripe_billing::Subscription) -> Result<()> {
    let stripe_sub_id = stripe_sub.id.to_string();

    let sub = subscriptions::Entity::find()
        .filter(subscriptions::Column::StripeSubscriptionId.eq(&stripe_sub_id))
        .one(&ctx.db)
        .await?;

    if let Some(sub) = sub {
        let mut active = sub.into_active_model();
        active.subscription_type = Set(SubscriptionType::Default.as_str().to_string());
        active.stripe_subscription_id = Set(None);
        active.has_been_cancelled = Set(false);
        active.expiry_date = Set(None);
        active.update(&ctx.db).await?;
    }

    Ok(())
}

#[debug_handler]
pub async fn stripe_webhook(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response> {
    let secret =
        std::env::var("STRIPE_WEBHOOK_SECRET").map_err(|_| Error::InternalServerError)?;

    let sig_header = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| Error::Unauthorized("missing stripe-signature".into()))?;

    let payload = std::str::from_utf8(&body).map_err(|_| Error::InternalServerError)?;

    let event = Webhook::construct_event(payload, sig_header, &secret)
        .map_err(|_| Error::Unauthorized("invalid stripe signature".into()))?;

    match event.data.object {
        EventObject::CheckoutSessionCompleted(session) => {
            handle_checkout_completed(&ctx, &session).await?;
        }
        EventObject::CustomerSubscriptionDeleted(sub) => {
            handle_subscription_deleted(&ctx, &sub).await?;
        }
        _ => {}
    }

    format::json(serde_json::json!({ "received": true }))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/webhooks/")
        .add("stripe", post(stripe_webhook))
}
