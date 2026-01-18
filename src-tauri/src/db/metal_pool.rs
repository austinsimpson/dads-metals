use serde::{Deserialize, Serialize};
use specta::Type;
use sqlx::{FromRow, Sqlite};

use crate::db::DbPool;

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
