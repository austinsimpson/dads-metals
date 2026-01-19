use tauri::State;

use crate::commands::map_db_error;
use crate::db::metal::{self, Metal};
use crate::db::DbPool;

#[tauri::command]
#[specta::specta]
pub async fn create_metal(pool: State<'_, DbPool>, metal: Metal) -> Result<Metal, String> {
    metal::create_metal(&pool, &metal)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn list_metals(pool: State<'_, DbPool>) -> Result<Vec<Metal>, String> {
    metal::list_metals(&pool).await.map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn get_metal(pool: State<'_, DbPool>, metal_id: String) -> Result<Option<Metal>, String> {
    metal::get_metal(&pool, &metal_id)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn update_metal(pool: State<'_, DbPool>, metal: Metal) -> Result<Metal, String> {
    metal::update_metal(&pool, &metal)
        .await
        .map_err(map_db_error)
}

#[tauri::command]
#[specta::specta]
pub async fn delete_metal(pool: State<'_, DbPool>, metal_id: String) -> Result<bool, String> {
    metal::delete_metal(&pool, &metal_id)
        .await
        .map_err(map_db_error)
}
