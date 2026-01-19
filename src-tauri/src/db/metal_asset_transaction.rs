use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use specta::Type;
use sqlx::{sqlite::SqliteRow, Row};

use crate::db::DbPool;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, sqlx::Type, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum MetalAssetTransactionType {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MetalAssetTransaction {
    pub id: String,
    pub asset_id: String,
    pub pool_id: String,
    pub transaction_type: MetalAssetTransactionType,
    #[serde(with = "naive_datetime_serde")]
    #[specta(type = String)]
    pub date: NaiveDateTime,
    pub unit_price: i64,
    pub quantity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct EarliestMetalTransactionDate {
    pub metal_id: String,
    pub symbol: String,
    #[serde(with = "naive_datetime_serde")]
    #[specta(type = String)]
    pub date: NaiveDateTime,
}

impl<'r> sqlx::FromRow<'r, SqliteRow> for MetalAssetTransaction {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        let date: String = row.try_get("date")?;
        let parsed_date = NaiveDateTime::parse_from_str(&date, "%Y-%m-%dT%H:%M:%S%.f")
            .map_err(|error| sqlx::Error::ColumnDecode {
                index: "date".to_string(),
                source: Box::new(error),
            })?;

        Ok(Self {
            id: row.try_get("id")?,
            asset_id: row.try_get("asset_id")?,
            pool_id: row.try_get("pool_id")?,
            transaction_type: row.try_get("transaction_type")?,
            date: parsed_date,
            unit_price: row.try_get("unit_price")?,
            quantity: row.try_get("quantity")?,
        })
    }
}

pub mod naive_datetime_serde {
    use chrono::NaiveDateTime;
    use serde::{Deserialize, Deserializer, Serializer};

    const FORMAT: &str = "%Y-%m-%dT%H:%M:%S%.f";

    pub fn serialize<S>(date_time: &NaiveDateTime, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&date_time.format(FORMAT).to_string())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<NaiveDateTime, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        NaiveDateTime::parse_from_str(&value, FORMAT).map_err(serde::de::Error::custom)
    }
}

pub async fn create_metal_asset_transaction(
    db: &DbPool,
    transaction: &MetalAssetTransaction,
) -> Result<MetalAssetTransaction, sqlx::Error> {
    let date = transaction.date.format("%Y-%m-%dT%H:%M:%S%.f");

    sqlx::query_as::<_, MetalAssetTransaction>(
        "INSERT INTO metal_asset_transaction (
            id, asset_id, pool_id, transaction_type, date, unit_price, quantity
        )
        VALUES (?, ?, ?, ?, ?, ?, ?)
        RETURNING id, asset_id, pool_id, transaction_type, date, unit_price, quantity",
    )
    .bind(&transaction.id)
    .bind(&transaction.asset_id)
    .bind(&transaction.pool_id)
    .bind(transaction.transaction_type)
    .bind(date.to_string())
    .bind(transaction.unit_price)
    .bind(transaction.quantity)
    .fetch_one(db)
    .await
}

pub async fn list_metal_asset_transactions(
    db: &DbPool,
) -> Result<Vec<MetalAssetTransaction>, sqlx::Error> {
    sqlx::query_as::<_, MetalAssetTransaction>(
        "SELECT id, asset_id, pool_id, transaction_type, date, unit_price, quantity
        FROM metal_asset_transaction
        ORDER BY date DESC",
    )
    .fetch_all(db)
    .await
}

pub async fn list_metal_asset_transactions_by_pool(
    db: &DbPool,
    pool_id: &str,
) -> Result<Vec<MetalAssetTransaction>, sqlx::Error> {
    sqlx::query_as::<_, MetalAssetTransaction>(
        "SELECT id, asset_id, pool_id, transaction_type, date, unit_price, quantity
        FROM metal_asset_transaction
        WHERE pool_id = ?
        ORDER BY date DESC",
    )
    .bind(pool_id)
    .fetch_all(db)
    .await
}

pub async fn list_metal_asset_transactions_by_asset(
    db: &DbPool,
    asset_id: &str,
) -> Result<Vec<MetalAssetTransaction>, sqlx::Error> {
    sqlx::query_as::<_, MetalAssetTransaction>(
        "SELECT id, asset_id, pool_id, transaction_type, date, unit_price, quantity
        FROM metal_asset_transaction
        WHERE asset_id = ?
        ORDER BY date DESC",
    )
    .bind(asset_id)
    .fetch_all(db)
    .await
}

pub async fn list_earliest_metal_transaction_dates(
    db: &DbPool,
) -> Result<Vec<EarliestMetalTransactionDate>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT metal.id AS metal_id, metal.symbol AS symbol, MIN(metal_asset_transaction.date) AS date
        FROM metal
        JOIN asset ON metal.id = asset.metal_id
        JOIN metal_asset_transaction ON asset.id = metal_asset_transaction.asset_id
        GROUP BY metal.id, metal.symbol
        ORDER BY metal.symbol",
    )
    .fetch_all(db)
    .await?;

    rows.into_iter()
        .map(|row| {
            let date: String = row.try_get("date")?;
            let parsed_date = NaiveDateTime::parse_from_str(&date, "%Y-%m-%dT%H:%M:%S%.f")
                .map_err(|error| sqlx::Error::ColumnDecode {
                    index: "date".to_string(),
                    source: Box::new(error),
                })?;

            Ok(EarliestMetalTransactionDate {
                metal_id: row.try_get("metal_id")?,
                symbol: row.try_get("symbol")?,
                date: parsed_date,
            })
        })
        .collect()
}

pub async fn get_metal_asset_transaction(
    db: &DbPool,
    transaction_id: &str,
) -> Result<Option<MetalAssetTransaction>, sqlx::Error> {
    sqlx::query_as::<_, MetalAssetTransaction>(
        "SELECT id, asset_id, pool_id, transaction_type, date, unit_price, quantity
        FROM metal_asset_transaction
        WHERE id = ?",
    )
    .bind(transaction_id)
    .fetch_optional(db)
    .await
}

pub async fn update_metal_asset_transaction(
    db: &DbPool,
    transaction: &MetalAssetTransaction,
) -> Result<MetalAssetTransaction, sqlx::Error> {
    let date = transaction.date.format("%Y-%m-%dT%H:%M:%S%.f");

    sqlx::query_as::<_, MetalAssetTransaction>(
        "UPDATE metal_asset_transaction
        SET asset_id = ?, pool_id = ?, transaction_type = ?, date = ?,
            unit_price = ?, quantity = ?
        WHERE id = ?
        RETURNING id, asset_id, pool_id, transaction_type, date, unit_price, quantity",
    )
    .bind(&transaction.asset_id)
    .bind(&transaction.pool_id)
    .bind(transaction.transaction_type)
    .bind(date.to_string())
    .bind(transaction.unit_price)
    .bind(transaction.quantity)
    .bind(&transaction.id)
    .fetch_one(db)
    .await
}

pub async fn delete_metal_asset_transaction(
    db: &DbPool,
    transaction_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM metal_asset_transaction WHERE id = ?")
        .bind(transaction_id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}
