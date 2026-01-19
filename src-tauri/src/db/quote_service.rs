use serde::{Deserialize, Serialize};
use specta::Type;
use sqlx::{FromRow, Sqlite};

use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Type)]
pub struct QuoteService {
    pub id: String,
    pub name: String,
}

pub async fn create_quote_service(
    db: &DbPool,
    service: &QuoteService,
) -> Result<QuoteService, sqlx::Error> {
    sqlx::query_as::<Sqlite, QuoteService>(
        "INSERT INTO quote_service (id, name) VALUES (?, ?) RETURNING id, name",
    )
    .bind(&service.id)
    .bind(&service.name)
    .fetch_one(db)
    .await
}

pub async fn list_quote_services(db: &DbPool) -> Result<Vec<QuoteService>, sqlx::Error> {
    sqlx::query_as::<Sqlite, QuoteService>(
        "SELECT id, name FROM quote_service ORDER BY name",
    )
    .fetch_all(db)
    .await
}

pub async fn get_quote_service(
    db: &DbPool,
    service_id: &str,
) -> Result<Option<QuoteService>, sqlx::Error> {
    sqlx::query_as::<Sqlite, QuoteService>("SELECT id, name FROM quote_service WHERE id = ?")
        .bind(service_id)
        .fetch_optional(db)
        .await
}

pub async fn update_quote_service(
    db: &DbPool,
    service: &QuoteService,
) -> Result<QuoteService, sqlx::Error> {
    sqlx::query_as::<Sqlite, QuoteService>(
        "UPDATE quote_service SET name = ? WHERE id = ? RETURNING id, name",
    )
    .bind(&service.name)
    .bind(&service.id)
    .fetch_one(db)
    .await
}

pub async fn delete_quote_service(db: &DbPool, service_id: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM quote_service WHERE id = ?")
        .bind(service_id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}
