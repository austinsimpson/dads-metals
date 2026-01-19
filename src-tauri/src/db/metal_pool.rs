use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use specta::Type;
use sqlx::{FromRow, Sqlite};
use std::collections::HashMap;

use crate::db::metal_asset_transaction::{
    list_metal_asset_transactions_by_pool, MetalAssetTransactionType,
};
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MetalPoolAssetSnapshot {
    pub asset_id: String,
    pub pool_id: String,
    pub quantity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MetalPoolSnapshot {
    pub assets: Vec<MetalPoolAssetSnapshot>,
    #[serde(with = "crate::db::metal_asset_transaction::naive_datetime_serde")]
    #[specta(type = String)]
    pub date: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Type)]
pub struct MetalPool {
    pub id: String,
    pub name: String,
    pub notes: Option<String>,
}

pub async fn create_pool(db: &DbPool, pool: &MetalPool) -> Result<MetalPool, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalPool>(
        "INSERT INTO pool (id, name, notes) VALUES (?, ?, ?) RETURNING id, name, notes",
    )
    .bind(&pool.id)
    .bind(&pool.name)
    .bind(&pool.notes)
    .fetch_one(db)
    .await
}

pub async fn list_pools(db: &DbPool) -> Result<Vec<MetalPool>, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalPool>("SELECT id, name, notes FROM pool ORDER BY name")
        .fetch_all(db)
        .await
}

pub async fn get_pool(db: &DbPool, pool_id: &str) -> Result<Option<MetalPool>, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalPool>("SELECT id, name, notes FROM pool WHERE id = ?")
        .bind(pool_id)
        .fetch_optional(db)
        .await
}

pub async fn update_pool(db: &DbPool, pool: &MetalPool) -> Result<MetalPool, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalPool>(
        "UPDATE pool SET name = ?, notes = ? WHERE id = ? RETURNING id, name, notes",
    )
    .bind(&pool.name)
    .bind(&pool.notes)
    .bind(&pool.id)
    .fetch_one(db)
    .await
}

pub async fn delete_pool(db: &DbPool, pool_id: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM pool WHERE id = ?")
        .bind(pool_id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn get_pool_snapshot(
    db: &DbPool,
    pool_id: &str,
) -> Result<Vec<MetalPoolSnapshot>, sqlx::Error> {
    let mut transactions = list_metal_asset_transactions_by_pool(db, pool_id).await?;
    transactions.sort_by(|left, right| left.date.cmp(&right.date));

    let mut state: HashMap<String, MetalPoolAssetSnapshot> = HashMap::new();
    let mut snapshots = Vec::with_capacity(transactions.len());

    for transaction in transactions {
        let entry = state.entry(transaction.asset_id.clone()).or_insert_with(|| {
            let asset_id = transaction.asset_id.clone();
            MetalPoolAssetSnapshot {
                asset_id,
                pool_id: transaction.pool_id.clone(),
                quantity: 0.0,
            }
        });

        match transaction.transaction_type {
            MetalAssetTransactionType::Buy => {
                entry.quantity += transaction.quantity;
            }
            MetalAssetTransactionType::Sell => {
                entry.quantity -= transaction.quantity;
            }
        }

        snapshots.push(MetalPoolSnapshot {
            assets: state.values().cloned().collect(),
            date: transaction.date,
        });
    }

    Ok(snapshots)
}
