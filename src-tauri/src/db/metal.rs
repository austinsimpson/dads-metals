use serde::{Deserialize, Serialize};
use specta::Type;
use sqlx::{FromRow, Sqlite};

use crate::db::weight::WeightUnit;
use crate::db::DbPool;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Type)]
pub struct Metal {
    pub id: String,
    pub name: String,
    pub symbol: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, sqlx::Type, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum AssetForm {
    Coin,
    Bar,
    Round,
    Ingot,
    Jewelry,
    Raw,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Type)]
pub struct MetalAsset {
    pub id: String,
    pub metal_id: String,
    pub name: String,
    pub form: AssetForm,
    pub purity: f64,
    pub weight: f64,
    pub weight_unit: WeightUnit,
    pub notes: Option<String>,
}

pub async fn create_metal(db: &DbPool, metal: &Metal) -> Result<Metal, sqlx::Error> {
    sqlx::query_as::<Sqlite, Metal>(
        "INSERT INTO metal (id, name, symbol) VALUES (?, ?, ?) RETURNING id, name, symbol",
    )
    .bind(&metal.id)
    .bind(&metal.name)
    .bind(&metal.symbol)
    .fetch_one(db)
    .await
}

pub async fn list_metals(db: &DbPool) -> Result<Vec<Metal>, sqlx::Error> {
    sqlx::query_as::<Sqlite, Metal>("SELECT id, name, symbol FROM metal ORDER BY name")
        .fetch_all(db)
        .await
}

pub async fn get_metal(db: &DbPool, metal_id: &str) -> Result<Option<Metal>, sqlx::Error> {
    sqlx::query_as::<Sqlite, Metal>("SELECT id, name, symbol FROM metal WHERE id = ?")
        .bind(metal_id)
        .fetch_optional(db)
        .await
}

pub async fn get_metal_by_symbol(db: &DbPool, symbol: &str) -> Result<Option<Metal>, sqlx::Error> {
    sqlx::query_as::<Sqlite, Metal>("SELECT id, name, symbol FROM metal WHERE symbol = ?")
        .bind(symbol)
        .fetch_optional(db)
        .await
}

pub async fn update_metal(db: &DbPool, metal: &Metal) -> Result<Metal, sqlx::Error> {
    sqlx::query_as::<Sqlite, Metal>(
        "UPDATE metal SET name = ?, symbol = ? WHERE id = ? RETURNING id, name, symbol",
    )
    .bind(&metal.name)
    .bind(&metal.symbol)
    .bind(&metal.id)
    .fetch_one(db)
    .await
}

pub async fn delete_metal(db: &DbPool, metal_id: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM metal WHERE id = ?")
        .bind(metal_id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}

pub async fn create_asset(db: &DbPool, asset: &MetalAsset) -> Result<MetalAsset, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAsset>(
        "INSERT INTO asset (
            id,  metal_id, name, form, purity, weight, weight_unit, notes
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        RETURNING id,  metal_id, name, form, purity, weight, weight_unit, notes",
    )
    .bind(&asset.id)
    .bind(&asset.metal_id)
    .bind(&asset.name)
    .bind(asset.form)
    .bind(asset.purity)
    .bind(asset.weight)
    .bind(asset.weight_unit)
    .bind(&asset.notes)
    .fetch_one(db)
    .await
}

pub async fn list_assets(db: &DbPool) -> Result<Vec<MetalAsset>, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAsset>(
        "SELECT id,  metal_id, name, form, purity, weight, weight_unit, notes
        FROM asset",
    )
    .fetch_all(db)
    .await
}

pub async fn get_asset(db: &DbPool, asset_id: &str) -> Result<Option<MetalAsset>, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAsset>(
        "SELECT id, metal_id, name, form, purity, weight, weight_unit, notes
        FROM asset
        WHERE id = ?",
    )
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

pub async fn get_metal_for_asset(
    db: &DbPool,
    asset_id: &str,
) -> Result<Option<Metal>, sqlx::Error> {
    sqlx::query_as::<Sqlite, Metal>(
        "SELECT metal.id, metal.name, metal.symbol
        FROM metal 
        JOIN asset ON metal.id = asset.metal_id
        WHERE asset.id = ?",
    )
    .bind(asset_id)
    .fetch_optional(db)
    .await
}

pub async fn update_asset(db: &DbPool, asset: &MetalAsset) -> Result<MetalAsset, sqlx::Error> {
    sqlx::query_as::<Sqlite, MetalAsset>(
        "UPDATE asset
        SET metal_id = ?, name = ?, form = ?, purity = ?, weight = ?,
            weight_unit = ?, notes = ?
        WHERE id = ?
        RETURNING id,  metal_id, name, form, purity, weight, weight_unit, notes",
    )
    .bind(&asset.metal_id)
    .bind(&asset.name)
    .bind(asset.form)
    .bind(asset.purity)
    .bind(asset.weight)
    .bind(asset.weight_unit)
    .bind(&asset.notes)
    .bind(&asset.id)
    .fetch_one(db)
    .await
}

pub async fn delete_asset(db: &DbPool, asset_id: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM asset WHERE id = ?")
        .bind(asset_id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}
