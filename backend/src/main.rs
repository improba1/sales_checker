mod api;
mod db;
mod models;
mod notifier;
mod scrapers;
mod worker;

use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url =
        env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:watcher.db".to_string());

    let pool = db::init_pool(&database_url).await?;

    let args: Vec<String> = env::args().collect();
    if args.len() >= 5 && args[1] == "--add" {
        let name = &args[2];
        let url = &args[3];
        let store = &args[4];
        let target_price: Option<f64> = args.get(5).and_then(|s| s.parse().ok());
        let currency = args.get(6).map(|s| s.as_str()).unwrap_or("BYN");

        let id = db::add_product(&pool, name, url, store, target_price, currency).await?;
        println!("Saved product id={id}: {name} ({store})");
        return Ok(());
    }

    if args.iter().any(|a| a == "--once") {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()?;
        worker::run_once(&pool, &client).await;
        return Ok(());
    }

    let interval_secs = env::var("CHECK_INTERVAL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3600);

    worker::run_loop(pool, interval_secs).await;
    Ok(())
}
