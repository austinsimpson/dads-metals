use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use specta::Type;
use sqlx::{sqlite::SqliteRow, Row};

use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MetalQuote {
    pub id: String,
    pub metal_id: String,
    pub service_id: String,
    pub price: i64,
    #[serde(with = "crate::db::metal_asset_transaction::naive_datetime_serde")]
    #[specta(type = String)]
    pub date: NaiveDateTime,
}

impl<'r> sqlx::FromRow<'r, SqliteRow> for MetalQuote {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        let date: String = row.try_get("date")?;
        let parsed_date =
            NaiveDateTime::parse_from_str(&date, "%Y-%m-%dT%H:%M:%S%.f").map_err(|error| {
                sqlx::Error::ColumnDecode {
                    index: "date".to_string(),
                    source: Box::new(error),
                }
            })?;

        Ok(Self {
            id: row.try_get("id")?,
            metal_id: row.try_get("metal_id")?,
            service_id: row.try_get("service_id")?,
            price: row.try_get("price")?,
            date: parsed_date,
        })
    }
}

pub async fn create_metal_quote(
    db: &DbPool,
    quote: &MetalQuote,
) -> Result<MetalQuote, sqlx::Error> {
    let date = quote.date.format("%Y-%m-%dT%H:%M:%S%.f");

    sqlx::query_as::<_, MetalQuote>(
        "INSERT INTO metal_quote (id, metal_id, service_id, price, date) VALUES (?, ?, ?, ?, ?)\
        RETURNING id, metal_id, service_id, price, date",
    )
    .bind(&quote.id)
    .bind(&quote.metal_id)
    .bind(&quote.service_id)
    .bind(quote.price)
    .bind(date.to_string())
    .fetch_one(db)
    .await
}

pub async fn list_metal_quotes(db: &DbPool) -> Result<Vec<MetalQuote>, sqlx::Error> {
    sqlx::query_as::<_, MetalQuote>(
        "SELECT id, metal_id, service_id, price, date FROM metal_quote ORDER BY date DESC",
    )
    .fetch_all(db)
    .await
}

pub async fn list_metal_quotes_by_service(
    db: &DbPool,
    service_id: &str,
) -> Result<Vec<MetalQuote>, sqlx::Error> {
    sqlx::query_as::<_, MetalQuote>(
        "SELECT id, metal_id, service_id, price, date
        FROM metal_quote
        WHERE service_id = ?
        ORDER BY date ASC",
    )
    .bind(service_id)
    .fetch_all(db)
    .await
}

pub async fn list_metal_quotes_by_service_and_symbol(
    db: &DbPool,
    service_id: &str,
    symbol: &str,
) -> Result<Vec<MetalQuote>, sqlx::Error> {
    sqlx::query_as::<_, MetalQuote>(
        "SELECT \
            metal_quote.id, \
            metal_quote.metal_id, \
            metal_quote.service_id, \
            metal_quote.price, \
            metal_quote.date \
        FROM metal_quote 
        JOIN metal ON metal.id = metal_quote.metal_id \
        WHERE metal_quote.service_id = ? AND metal.symbol = ? \
        ORDER BY date DESC",
    )
    .bind(service_id)
    .bind(symbol)
    .fetch_all(db)
    .await
}

pub async fn get_metal_quote(
    db: &DbPool,
    quote_id: &str,
) -> Result<Option<MetalQuote>, sqlx::Error> {
    sqlx::query_as::<_, MetalQuote>(
        "SELECT id, metal_id, service_id, price, date FROM metal_quote WHERE id = ?",
    )
    .bind(quote_id)
    .fetch_optional(db)
    .await
}

pub async fn update_metal_quote(
    db: &DbPool,
    quote: &MetalQuote,
) -> Result<MetalQuote, sqlx::Error> {
    let date = quote.date.format("%Y-%m-%dT%H:%M:%S%.f");

    sqlx::query_as::<_, MetalQuote>(
        "UPDATE metal_quote SET metal_id = ?, service_id = ?, price = ?, date = ? WHERE id = ?\
        RETURNING id, metal_id, service_id, price, date",
    )
    .bind(&quote.metal_id)
    .bind(&quote.service_id)
    .bind(quote.price)
    .bind(date.to_string())
    .bind(&quote.id)
    .fetch_one(db)
    .await
}

pub async fn delete_metal_quote(db: &DbPool, quote_id: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM metal_quote WHERE id = ?")
        .bind(quote_id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}
