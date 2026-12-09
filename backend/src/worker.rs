use crate::{db, scrapers};
use reqwest::Client;
use sqlx::SqlitePool;
use std::time::Duration;
use tokio::time::sleep;

pub async fn run_once(pool: &SqlitePool, client: &Client) {
    let products = match db::get_active_products(pool).await {
        Ok(items) => items,
        Err(e) => {
            eprintln!("[worker] failed to load products: {e}");
            return;
        }
    };

    if products.is_empty() {
        println!("[worker] no active products in database yet");
        return;
    }

    for product in products {
        match scrapers::scrape_by_store(client, &product.store, &product.url).await {
            Ok(scraped) => {
                let prev = db::get_latest_price(pool, product.id).await.ok().flatten();

                if let Err(e) =
                    db::insert_price_record(pool, product.id, scraped.price, scraped.in_stock).await
                {
                    eprintln!("[worker] failed to save price for {}: {e}", product.name);
                    continue;
                }

                match prev {
                    Some(last) if (last.price - scraped.price).abs() > f64::EPSILON => {
                        println!(
                            "[price] {} ({}): {} -> {} {}",
                            product.name, product.store, last.price, scraped.price, product.currency
                        );
                    }
                    None => {
                        println!(
                            "[price] initial {} ({}): {} {}",
                            product.name, product.store, scraped.price, product.currency
                        );
                    }
                    _ => {
                        println!(
                            "[ok] {} ({}): {} {} (unchanged)",
                            product.name, product.store, scraped.price, product.currency
                        );
                    }
                }

                if let Some(target) = product.target_price {
                    if scraped.price <= target {
                        println!(
                            "[ALERT] {} reached target price! current: {} {}, target: {} {}",
                            product.name, scraped.price, product.currency, target, product.currency
                        );
                    }
                }
            }
            Err(e) => {
                eprintln!("[error] failed to scrape {} ({}): {e}", product.name, product.url);
            }
        }

        // Небольшая пауза между запросами к магазинам
        sleep(Duration::from_secs(2)).await;
    }
}

pub async fn run_loop(pool: SqlitePool, interval_secs: u64) {
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .expect("failed to build reqwest client");

    loop {
        run_once(&pool, &client).await;
        sleep(Duration::from_secs(interval_secs)).await;
    }
}
