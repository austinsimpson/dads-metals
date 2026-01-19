mod commands;
mod db;
mod quote_service;
mod quote_sync;

use chrono::Utc;
use tauri::Manager;

use crate::{
    commands::{
        create_asset, create_metal, create_metal_asset_transaction, create_pool, delete_asset,
        delete_metal, delete_metal_asset_transaction, delete_pool, get_asset, get_metal,
        get_metal_asset_transaction, get_pool, get_pool_price_history, get_pool_snapshot,
        list_assets, list_metal_asset_transactions, list_metal_asset_transactions_by_asset,
        list_metal_asset_transactions_by_pool, list_metals, list_pools, update_asset, update_metal,
        update_metal_asset_transaction, update_pool,
    },
    quote_sync::QuoteSync,
};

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
                get_pool_price_history,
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

            let quote_sync_price_bootstrap = quote_sync.clone();
            let pool_price_bootstrap = pool.clone();
            tauri::async_runtime::spawn(async move {
                let earliest_metal_transactions =
                    db::metal_asset_transaction::list_earliest_metal_transaction_dates(
                        &pool_price_bootstrap,
                    )
                    .await;

                let earliest_metal_transactions = if let Ok(e) = earliest_metal_transactions {
                    e
                } else {
                    return;
                };

                for transaction in earliest_metal_transactions {
                    println!("starting sync attempt for {}", transaction.symbol);
                    quote_sync_price_bootstrap
                        .sync_symbol(transaction.symbol, transaction.date, Utc::now().naive_utc())
                        .await;
                }
            });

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
            get_pool_price_history,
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
