use tauri::State;

use crate::commands::map_db_error;
use crate::db::metal::{self, MetalAsset};
use crate::db::DbPool;

#[tauri::command]
#[specta::specta]
pub async fn create_asset(pool: State<'_, DbPool>, asset: MetalAsset) -> Result<MetalAsset, String> {
    metal::create_asset(&pool, &asset)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn list_assets(pool: State<'_, DbPool>) -> Result<Vec<MetalAsset>, String> {
    metal::list_assets(&pool).await.map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn get_asset(
    pool: State<'_, DbPool>,
    asset_id: String,
) -> Result<Option<MetalAsset>, String> {
    metal::get_asset(&pool, &asset_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn update_asset(pool: State<'_, DbPool>, asset: MetalAsset) -> Result<MetalAsset, String> {
    metal::update_asset(&pool, &asset)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn delete_asset(pool: State<'_, DbPool>, asset_id: String) -> Result<bool, String> {
    metal::delete_asset(&pool, &asset_id)
        .await
        .map_err(map_db_error)
}
