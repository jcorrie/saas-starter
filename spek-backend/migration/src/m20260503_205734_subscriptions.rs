use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "subscriptions",
            &[
                ("id", ColType::PkAuto),
                ("subscription_type", ColType::String),
                ("expiry_date", ColType::DateNull),
                ("has_been_cancelled", ColType::Boolean),
                ("stripe_subscription_id", ColType::StringNull),
            ],
            &[("user", "")],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "subscriptions").await
    }
}
