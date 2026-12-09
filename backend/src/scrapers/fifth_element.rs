use crate::models::ScrapedPrice;
use reqwest::Client;
use scraper::{Html, Selector};
use std::error::Error;

pub async fn scrape_product(
    client: &Client,
    url: &str,
) -> Result<ScrapedPrice, Box<dyn Error + Send + Sync>> {
    let response = client
        .get(url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8")
        .header("Accept-Language", "ru-RU,ru;q=0.9,en-US;q=0.8,en;q=0.7")
        .send()
        .await?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!("HTTP {status} while fetching {url}").into());
    }

    let html_text = response.text().await?;
    parse_product_html(&html_text)
}

fn parse_product_html(html_text: &str) -> Result<ScrapedPrice, Box<dyn Error + Send + Sync>> {
    let document = Html::parse_document(html_text);

    let price_selector = Selector::parse(".p-price__actual")
        .map_err(|e| format!("Invalid price selector: {e}"))?;

    let price_el = document
        .select(&price_selector)
        .next()
        .ok_or("Price element (.p-price__actual) not found — check layout or anti-bot page")?;

    let raw_price: String = price_el
        .text()
        .collect::<Vec<_>>()
        .join("")
        .replace('\u{a0}', "")
        .replace(' ', "")
        .replace(',', ".")
        .trim()
        .to_string();

    // Оставляем цифры и точку на случай, если внутри попадется символ валюты или мусор
    let cleaned_price: String = raw_price
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();

    let price: f64 = cleaned_price
        .parse()
        .map_err(|e| format!("Failed to parse price from '{raw_price}' (cleaned: '{cleaned_price}'): {e}"))?;

    let in_stock = match Selector::parse("add-to-cart-button") {
        Ok(btn_sel) => document
            .select(&btn_sel)
            .next()
            .and_then(|el| el.attr("status"))
            .map(|s| s.eq_ignore_ascii_case("instock"))
            .unwrap_or(true),
        Err(_) => true,
    };

    Ok(ScrapedPrice { price, in_stock })
}
