pub use super::_entities::subscriptions::{ActiveModel, Entity, Model};
use loco_rs::prelude::*;
use sea_orm::entity::prelude::*;
pub type Subscriptions = Entity;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum SubscriptionType {
    Default,
    Premium,
}

impl SubscriptionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            SubscriptionType::Default => "Default",
            SubscriptionType::Premium => "Premium",
        }
    }
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if !insert && self.updated_at.is_unchanged() {
            let mut this = self;
            this.updated_at = sea_orm::ActiveValue::Set(chrono::Utc::now().into());
            Ok(this)
        } else {
            Ok(self)
        }
    }
}

// implement your read-oriented logic here
impl Model {
    pub async fn create_default(db: &DatabaseConnection, user_id: i32) -> ModelResult<Self> {
        let subscription = ActiveModel {
            user_id: Set(user_id),
            subscription_type: Set(SubscriptionType::Default.as_str().to_string()),
            has_been_cancelled: Set(false),
            ..Default::default()
        }
        .insert(db)
        .await?;

        Ok(subscription)
    }
}

// implement your write-oriented logic here
impl ActiveModel {}

/// Fetches `current_period_end` for a Stripe subscription and converts it to a NaiveDate.
pub async fn fetch_stripe_period_end(
    stripe_key: &str,
    stripe_sub_id: &str,
) -> Option<chrono::NaiveDate> {
    let client = stripe::Client::new(stripe_key);
    let sub = stripe_billing::subscription::RetrieveSubscription::new(stripe_sub_id)
        .send(&client)
        .await
        .ok()?;
    let ts = sub.items.data.first()?.current_period_end;
    chrono::NaiveDateTime::from_timestamp_opt(ts, 0).map(|ndt| ndt.date())
}
