pub mod fifth_element;

use crate::models::ScrapedPrice;
use reqwest::Client;
use std::error::Error;

pub async fn scrape_by_store(
    client: &Client,
    store: &str,
    url: &str,
) -> Result<ScrapedPrice, Box<dyn Error + Send + Sync>> {
    match store.to_lowercase().as_str() {
        "5element" | "fifth_element" => fifth_element::scrape_product(client, url).await,
        other => Err(format!("Unsupported store: {other}").into()),
    }
}
