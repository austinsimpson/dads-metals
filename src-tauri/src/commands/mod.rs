pub mod asset;
pub mod metal;
pub mod pool;
pub mod transaction;

pub(crate) fn map_db_error(error: sqlx::Error) -> String {
    error.to_string()
}

pub use asset::{create_asset, delete_asset, get_asset, list_assets, update_asset};
pub use metal::{create_metal, delete_metal, get_metal, list_metals, update_metal};
pub use pool::{
    create_pool, delete_pool, get_pool, get_pool_price_history, get_pool_snapshot, list_pools,
    update_pool,
};
pub use transaction::{
    create_metal_asset_transaction, delete_metal_asset_transaction, get_metal_asset_transaction,
    list_metal_asset_transactions, list_metal_asset_transactions_by_asset,
    list_metal_asset_transactions_by_pool, update_metal_asset_transaction,
};
