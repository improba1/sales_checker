use crate::models::{PriceRecord, Product};
use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

pub async fn init_pool(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

pub async fn add_product(
    pool: &SqlitePool,
    name: &str,
    url: &str,
    store: &str,
    target_price: Option<f64>,
    currency: &str,
) -> Result<i64, sqlx::Error> {
    let rec = sqlx::query!(
        r#"
        INSERT INTO products (name, url, store, target_price, currency)
        VALUES (?1, ?2, ?3, ?4, ?5)
        ON CONFLICT(url) DO UPDATE SET
            name = excluded.name,
            target_price = excluded.target_price,
            is_active = 1
        RETURNING id
        "#,
        name,
        url,
        store,
        target_price,
        currency
    )
    .fetch_one(pool)
    .await?;

    Ok(rec.id)
}

pub async fn get_active_products(pool: &SqlitePool) -> Result<Vec<Product>, sqlx::Error> {
    sqlx::query_as!(
        Product,
        r#"
        SELECT
            id as "id!",
            name,
            url,
            store,
            target_price,
            currency,
            is_active as "is_active!",
            created_at as "created_at!"
        FROM products
        WHERE is_active = 1
        ORDER BY id ASC
        "#
    )
    .fetch_all(pool)
    .await
}

pub async fn get_latest_price(
    pool: &SqlitePool,
    product_id: i64,
) -> Result<Option<PriceRecord>, sqlx::Error> {
    sqlx::query_as!(
        PriceRecord,
        r#"
        SELECT
            id as "id!",
            product_id as "product_id!",
            price,
            in_stock as "in_stock!",
            checked_at as "checked_at!"
        FROM price_history
        WHERE product_id = ?1
        ORDER BY checked_at DESC, id DESC
        LIMIT 1
        "#,
        product_id
    )
    .fetch_optional(pool)
    .await
}

pub async fn insert_price_record(
    pool: &SqlitePool,
    product_id: i64,
    price: f64,
    in_stock: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO price_history (product_id, price, in_stock)
        VALUES (?1, ?2, ?3)
        "#,
        product_id,
        price,
        in_stock
    )
    .execute(pool)
    .await?;

    Ok(())
}
