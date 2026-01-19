use chrono::Utc;
use tauri::State;

use crate::commands::map_db_error;
use crate::db::metal::{self};
use crate::db::metal_asset_transaction::{self, MetalAssetTransaction};
use crate::db::DbPool;
use crate::quote_sync::QuoteSync;

#[tauri::command]
#[specta::specta]
pub async fn create_metal_asset_transaction(
    pool: State<'_, DbPool>,
    quote_sync: State<'_, QuoteSync>,
    transaction: MetalAssetTransaction,
) -> Result<MetalAssetTransaction, String> {
    let created = metal_asset_transaction::create_metal_asset_transaction(&pool, &transaction)
        .await
        .map_err(map_db_error)?;

    let metal_opt = metal::get_metal_for_asset(&pool, &transaction.asset_id)
        .await
        .map_err(map_db_error)?;

    if let Some(metal) = metal_opt {
        let start = transaction.date;
        let end = Utc::now().naive_utc();
        quote_sync.sync_symbol(metal.symbol, start, end).await;
    };

    Ok(created)
}

#[tauri::command]
#[specta::specta]
pub async fn list_metal_asset_transactions(
    pool: State<'_, DbPool>,
) -> Result<Vec<MetalAssetTransaction>, String> {
    metal_asset_transaction::list_metal_asset_transactions(&pool)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn list_metal_asset_transactions_by_pool(
    pool: State<'_, DbPool>,
    pool_id: String,
) -> Result<Vec<MetalAssetTransaction>, String> {
    metal_asset_transaction::list_metal_asset_transactions_by_pool(&pool, &pool_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn list_metal_asset_transactions_by_asset(
    pool: State<'_, DbPool>,
    asset_id: String,
) -> Result<Vec<MetalAssetTransaction>, String> {
    metal_asset_transaction::list_metal_asset_transactions_by_asset(&pool, &asset_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn get_metal_asset_transaction(
    pool: State<'_, DbPool>,
    transaction_id: String,
) -> Result<Option<MetalAssetTransaction>, String> {
    metal_asset_transaction::get_metal_asset_transaction(&pool, &transaction_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn update_metal_asset_transaction(
    pool: State<'_, DbPool>,
    transaction: MetalAssetTransaction,
) -> Result<MetalAssetTransaction, String> {
    metal_asset_transaction::update_metal_asset_transaction(&pool, &transaction)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn delete_metal_asset_transaction(
    pool: State<'_, DbPool>,
    transaction_id: String,
) -> Result<bool, String> {
    metal_asset_transaction::delete_metal_asset_transaction(&pool, &transaction_id)
        .await
        .map_err(map_db_error)
}
