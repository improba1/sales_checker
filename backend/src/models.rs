use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub store: String,
    pub target_price: Option<f64>,
    pub currency: String,
    pub is_active: bool,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PriceRecord {
    pub id: i64,
    pub product_id: i64,
    pub price: f64,
    pub in_stock: bool,
    pub checked_at: NaiveDateTime,
}

#[derive(Debug, Clone)]
pub struct ScrapedPrice {
    pub price: f64,
    pub in_stock: bool,
}
