use tauri::State;

use crate::commands::map_db_error;
use crate::db::metal_pool::{
    self, MetalPool, MetalPoolPriceHistory, MetalPoolSnapshot,
};
use crate::db::DbPool;

#[tauri::command]
#[specta::specta]
pub async fn create_pool(pool: State<'_, DbPool>, payload: MetalPool) -> Result<MetalPool, String> {
    metal_pool::create_pool(&pool, &payload)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn list_pools(pool: State<'_, DbPool>) -> Result<Vec<MetalPool>, String> {
    metal_pool::list_pools(&pool).await.map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn get_pool(pool: State<'_, DbPool>, pool_id: String) -> Result<Option<MetalPool>, String> {
    metal_pool::get_pool(&pool, &pool_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn update_pool(pool: State<'_, DbPool>, payload: MetalPool) -> Result<MetalPool, String> {
    metal_pool::update_pool(&pool, &payload)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn delete_pool(pool: State<'_, DbPool>, pool_id: String) -> Result<bool, String> {
    metal_pool::delete_pool(&pool, &pool_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn get_pool_snapshot(
    pool: State<'_, DbPool>,
    pool_id: String,
) -> Result<Vec<MetalPoolSnapshot>, String> {
    metal_pool::get_pool_snapshot(&pool, &pool_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn get_pool_price_history(
    pool: State<'_, DbPool>,
    pool_id: String,
    service_id: String,
) -> Result<MetalPoolPriceHistory, String> {
    metal_pool::get_pool_price_history(&pool, &pool_id, &service_id)
        .await
        .map_err(map_db_error)
}
