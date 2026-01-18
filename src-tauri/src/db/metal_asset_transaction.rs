use serde::{Deserialize, Serialize};
use specta::Type;
use sqlx::{FromRow, Sqlite};

use crate::db::DbPool;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, sqlx::Type, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum MetalAssetTransactionType {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Type)]
pub struct MetalAssetTransaction {
    pub id: String,
    pub asset_id: String,
    pub pool_id: String,
    pub transaction_type: MetalAssetTransactionType,
    pub transaction_date: String,
    pub transaction_amount: i64,
}

pub async fn create_metal_asset_transaction(
    db: &DbPool,
    transaction: &MetalAssetTransaction,
) -> Result<MetalAssetTransaction, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAssetTransaction>(
        "INSERT INTO metal_asset_transaction (
            id, asset_id, pool_id, transaction_type, transaction_date, transaction_amount
        )
        VALUES (?, ?, ?, ?, ?, ?)
        RETURNING id, asset_id, pool_id, transaction_type, transaction_date, transaction_amount",
    )
    .bind(&transaction.id)
    .bind(&transaction.asset_id)
    .bind(&transaction.pool_id)
    .bind(transaction.transaction_type)
    .bind(&transaction.transaction_date)
    .bind(transaction.transaction_amount)
    .fetch_one(db)
    .await
}

pub async fn list_metal_asset_transactions(
    db: &DbPool,
) -> Result<Vec<MetalAssetTransaction>, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAssetTransaction>(
        "SELECT id, asset_id, pool_id, transaction_type, transaction_date, transaction_amount
        FROM metal_asset_transaction
        ORDER BY transaction_date DESC",
    )
    .fetch_all(db)
    .await
}

pub async fn list_metal_asset_transactions_by_pool(
    db: &DbPool,
    pool_id: &str,
) -> Result<Vec<MetalAssetTransaction>, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAssetTransaction>(
        "SELECT id, asset_id, pool_id, transaction_type, transaction_date, transaction_amount
        FROM metal_asset_transaction
        WHERE pool_id = ?
        ORDER BY transaction_date DESC",
    )
    .bind(pool_id)
    .fetch_all(db)
    .await
}

pub async fn list_metal_asset_transactions_by_asset(
    db: &DbPool,
    asset_id: &str,
) -> Result<Vec<MetalAssetTransaction>, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAssetTransaction>(
        "SELECT id, asset_id, pool_id, transaction_type, transaction_date, transaction_amount
        FROM metal_asset_transaction
        WHERE asset_id = ?
        ORDER BY transaction_date DESC",
    )
    .bind(asset_id)
    .fetch_all(db)
    .await
}

pub async fn get_metal_asset_transaction(
    db: &DbPool,
    transaction_id: &str,
) -> Result<Option<MetalAssetTransaction>, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAssetTransaction>(
        "SELECT id, asset_id, pool_id, transaction_type, transaction_date, transaction_amount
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
    sqlx::query_as::<Sqlite, MetalAssetTransaction>(
        "UPDATE metal_asset_transaction
        SET asset_id = ?, pool_id = ?, transaction_type = ?, transaction_date = ?,
            transaction_amount = ?
        WHERE id = ?
        RETURNING id, asset_id, pool_id, transaction_type, transaction_date, transaction_amount",
    )
    .bind(&transaction.asset_id)
    .bind(&transaction.pool_id)
    .bind(transaction.transaction_type)
    .bind(&transaction.transaction_date)
    .bind(transaction.transaction_amount)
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
