mod db;
mod quote_service;
mod quote_sync;

use chrono::{DateTime, NaiveDateTime, Utc};
use tauri::{Manager, State};

use crate::db::metal::{self, Metal, MetalAsset};
use crate::db::metal_asset_transaction::{self, MetalAssetTransaction};
use crate::db::metal_pool::{self, MetalPool, MetalPoolSnapshot};
use crate::db::DbPool;
use crate::quote_sync::QuoteSync;

fn map_db_error(error: sqlx::Error) -> String {
    error.to_string()
}

#[tauri::command]
#[specta::specta]
async fn create_metal(pool: State<'_, DbPool>, metal: Metal) -> Result<Metal, String> {
    metal::create_metal(&pool, &metal)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn list_metals(pool: State<'_, DbPool>) -> Result<Vec<Metal>, String> {
    metal::list_metals(&pool).await.map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn get_metal(pool: State<'_, DbPool>, metal_id: String) -> Result<Option<Metal>, String> {
    metal::get_metal(&pool, &metal_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn update_metal(pool: State<'_, DbPool>, metal: Metal) -> Result<Metal, String> {
    metal::update_metal(&pool, &metal)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn delete_metal(pool: State<'_, DbPool>, metal_id: String) -> Result<bool, String> {
    metal::delete_metal(&pool, &metal_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn create_pool(pool: State<'_, DbPool>, payload: MetalPool) -> Result<MetalPool, String> {
    metal_pool::create_pool(&pool, &payload)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn list_pools(pool: State<'_, DbPool>) -> Result<Vec<MetalPool>, String> {
    metal_pool::list_pools(&pool).await.map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn get_pool(pool: State<'_, DbPool>, pool_id: String) -> Result<Option<MetalPool>, String> {
    metal_pool::get_pool(&pool, &pool_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn update_pool(pool: State<'_, DbPool>, payload: MetalPool) -> Result<MetalPool, String> {
    metal_pool::update_pool(&pool, &payload)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn delete_pool(pool: State<'_, DbPool>, pool_id: String) -> Result<bool, String> {
    metal_pool::delete_pool(&pool, &pool_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn get_pool_snapshot(
    pool: State<'_, DbPool>,
    pool_id: String,
) -> Result<Vec<MetalPoolSnapshot>, String> {
    metal_pool::get_pool_snapshot(&pool, &pool_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn create_asset(pool: State<'_, DbPool>, asset: MetalAsset) -> Result<MetalAsset, String> {
    metal::create_asset(&pool, &asset)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn list_assets(pool: State<'_, DbPool>) -> Result<Vec<MetalAsset>, String> {
    metal::list_assets(&pool).await.map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn get_asset(
    pool: State<'_, DbPool>,
    asset_id: String,
) -> Result<Option<MetalAsset>, String> {
    metal::get_asset(&pool, &asset_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn update_asset(pool: State<'_, DbPool>, asset: MetalAsset) -> Result<MetalAsset, String> {
    metal::update_asset(&pool, &asset)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn delete_asset(pool: State<'_, DbPool>, asset_id: String) -> Result<bool, String> {
    metal::delete_asset(&pool, &asset_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn create_metal_asset_transaction(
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
async fn list_metal_asset_transactions(
    pool: State<'_, DbPool>,
) -> Result<Vec<MetalAssetTransaction>, String> {
    metal_asset_transaction::list_metal_asset_transactions(&pool)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn list_metal_asset_transactions_by_pool(
    pool: State<'_, DbPool>,
    pool_id: String,
) -> Result<Vec<MetalAssetTransaction>, String> {
    metal_asset_transaction::list_metal_asset_transactions_by_pool(&pool, &pool_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn list_metal_asset_transactions_by_asset(
    pool: State<'_, DbPool>,
    asset_id: String,
) -> Result<Vec<MetalAssetTransaction>, String> {
    metal_asset_transaction::list_metal_asset_transactions_by_asset(&pool, &asset_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn get_metal_asset_transaction(
    pool: State<'_, DbPool>,
    transaction_id: String,
) -> Result<Option<MetalAssetTransaction>, String> {
    metal_asset_transaction::get_metal_asset_transaction(&pool, &transaction_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn update_metal_asset_transaction(
    pool: State<'_, DbPool>,
    transaction: MetalAssetTransaction,
) -> Result<MetalAssetTransaction, String> {
    metal_asset_transaction::update_metal_asset_transaction(&pool, &transaction)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
async fn delete_metal_asset_transaction(
    pool: State<'_, DbPool>,
    transaction_id: String,
) -> Result<bool, String> {
    metal_asset_transaction::delete_metal_asset_transaction(&pool, &transaction_id)
        .await
        .map_err(map_db_error)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(debug_assertions)]
    {
        use specta_typescript::BigIntExportBehavior;

        tauri_specta::Builder::<tauri::Wry>::new()
            .commands(tauri_specta::collect_commands![
                create_metal,
                list_metals,
                get_metal,
                update_metal,
                delete_metal,
                create_pool,
                list_pools,
                get_pool,
                update_pool,
                delete_pool,
                get_pool_snapshot,
                create_asset,
                list_assets,
                get_asset,
                update_asset,
                delete_asset,
                create_metal_asset_transaction,
                list_metal_asset_transactions,
                list_metal_asset_transactions_by_pool,
                list_metal_asset_transactions_by_asset,
                get_metal_asset_transaction,
                update_metal_asset_transaction,
                delete_metal_asset_transaction,
            ])
            .export(
                specta_typescript::Typescript::default().bigint(BigIntExportBehavior::Number),
                "../src/bindings.ts",
            )
            .expect("failed to export tauri bindings");
    }

    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data directory");

            std::fs::create_dir_all(&app_data_dir).expect("failed to create app data directory");

            let db_path = app_data_dir.join("metals.db");
            let pool = tauri::async_runtime::block_on(db::init_db(&db_path))
                .expect("failed to initialize database");

            let quote_sync = QuoteSync::spawn(pool.clone());

            app.manage(pool);
            app.manage(quote_sync);

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            create_metal,
            list_metals,
            get_metal,
            update_metal,
            delete_metal,
            create_pool,
            list_pools,
            get_pool,
            update_pool,
            delete_pool,
            get_pool_snapshot,
            create_asset,
            list_assets,
            get_asset,
            update_asset,
            delete_asset,
            create_metal_asset_transaction,
            list_metal_asset_transactions,
            list_metal_asset_transactions_by_pool,
            list_metal_asset_transactions_by_asset,
            get_metal_asset_transaction,
            update_metal_asset_transaction,
            delete_metal_asset_transaction,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
