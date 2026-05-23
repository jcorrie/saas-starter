#[allow(unused_imports)]
use loco_rs::{cli::playground, prelude::*};
use spek_backend::app::App;
use stripe::Client;
use stripe_core::customer::CreateCustomer;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    let _ctx = playground::<App>().await?;

    // let active_model: articles::ActiveModel = articles::ActiveModel {
    //     title: Set(Some("how to build apps in 3 steps".to_string())),
    //     content: Set(Some("use Loco: https://loco.rs".to_string())),
    //     ..Default::default()
    // };
    // active_model.insert(&ctx.db).await.unwrap();

    // let res = articles::Entity::find().all(&ctx.db).await.unwrap();
    // println!("{:?}", res);
    println!("welcome to playground. edit me at `examples/playground.rs`");
    // 1. Initialize the client
    // i
    let secret_key = std::env::var("STRIPE_SECRET_KEY")?;
    let client = Client::new(secret_key);

    // 2. Create a customer using the builder pattern
    let customer = CreateCustomer::new()
        .name("Alexander Lyon")
        .email("test@async-stripe.com")
        .description("A fake customer that is used to illustrate the examples in async-stripe.")
        .metadata([(String::from("async-stripe"), String::from("true"))])
        .send(&client)
        .await
        .map_err(|e| Error::Message(e.to_string()))?;

    println!(
        "Successfully created customer: {} ({})",
        customer.name.unwrap_or_default(),
        customer.id
    );

    Ok(())
}
