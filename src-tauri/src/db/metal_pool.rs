use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use specta::Type;
use sqlx::{FromRow, Sqlite};
use std::collections::HashMap;

use crate::db::metal::{self, MetalAsset};
use crate::db::metal_asset_transaction::{
    list_metal_asset_transactions_by_pool, MetalAssetTransactionType,
};
use crate::db::metal_quote;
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

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MetalPoolPrice {
    #[serde(with = "crate::db::metal_asset_transaction::naive_datetime_serde")]
    #[specta(type = String)]
    pub date: NaiveDateTime,
    pub price: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MetalPoolAssetPriceHistory {
    pub asset: MetalAsset,
    pub prices: Vec<MetalPoolPrice>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct MetalPoolPriceHistory {
    pub assets: Vec<MetalPoolAssetPriceHistory>,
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

pub async fn get_pool_price_history(
    db: &DbPool,
    pool_id: &str,
    service_id: &str,
) -> Result<MetalPoolPriceHistory, sqlx::Error> {
    let snapshots = get_pool_snapshot(db, pool_id).await?;
    if snapshots.is_empty() {
        return Ok(MetalPoolPriceHistory { assets: Vec::new() });
    }

    let mut asset_ids = Vec::new();
    for snapshot in &snapshots {
        for asset in &snapshot.assets {
            if !asset_ids.contains(&asset.asset_id) {
                asset_ids.push(asset.asset_id.clone());
            }
        }
    }

    let mut asset_map = HashMap::new();
    for asset_id in asset_ids {
        if let Some(asset) = metal::get_asset(db, asset_id.as_str()).await? {
            asset_map.insert(asset.id.clone(), asset);
        }
    }

    let quotes = metal_quote::list_metal_quotes_by_service(db, service_id).await?;
    if quotes.is_empty() {
        return Ok(MetalPoolPriceHistory { assets: Vec::new() });
    }

    let mut quote_dates = Vec::new();
    let mut quote_map: HashMap<String, HashMap<NaiveDateTime, i64>> = HashMap::new();
    for quote in quotes {
        if quote_dates.last().copied() != Some(quote.date) {
            quote_dates.push(quote.date);
        }

        quote_map
            .entry(quote.metal_id.clone())
            .or_default()
            .insert(quote.date, quote.price);
    }

    let mut snapshot_map: HashMap<String, Vec<(NaiveDateTime, f64)>> = HashMap::new();
    for snapshot in &snapshots {
        for asset_snapshot in &snapshot.assets {
            snapshot_map
                .entry(asset_snapshot.asset_id.clone())
                .or_default()
                .push((snapshot.date, asset_snapshot.quantity));
        }
    }

    let mut asset_histories = Vec::new();
    for (asset_id, asset) in asset_map.iter() {
        let metal_quotes = quote_map.get(&asset.metal_id);
        let pure_ounces =
            crate::db::weight::WeightUnit::convert_to_ounces(asset.weight_unit, asset.weight)
                * asset.purity;
        let asset_snapshots = snapshot_map.get(asset_id).map(Vec::as_slice).unwrap_or(&[]);
        let mut snapshot_index = 0;
        let mut current_quantity: Option<f64> = None;

        let mut prices = Vec::with_capacity(quote_dates.len());
        for quote_date in &quote_dates {
            while snapshot_index < asset_snapshots.len()
                && asset_snapshots[snapshot_index].0 <= *quote_date
            {
                current_quantity = Some(asset_snapshots[snapshot_index].1);
                snapshot_index += 1;
            }

            let price = match (metal_quotes, current_quantity) {
                (Some(metal_quotes), Some(quantity)) => metal_quotes
                    .get(quote_date)
                    .map(|quote_price| (*quote_price as f64 * pure_ounces * quantity).round() as i64),
                _ => None,
            };

            prices.push(MetalPoolPrice {
                date: *quote_date,
                price,
            });
        }

        asset_histories.push(MetalPoolAssetPriceHistory {
            asset: asset.clone(),
            prices,
        });
    }

    Ok(MetalPoolPriceHistory {
        assets: asset_histories,
    })
}
