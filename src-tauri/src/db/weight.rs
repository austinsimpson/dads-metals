use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, sqlx::Type, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum WeightUnit {
    Ounce,
    TroyOunce,
    Gram,
    Pennyweight,
}

impl WeightUnit {
    pub fn convert_to_ounces(from: Self, value: f64) -> f64 {
        match from {
            Self::Ounce => value,
            Self::TroyOunce => value * 1.09714,
            Self::Gram => value * 0.035274,
            Self::Pennyweight => value * 0.0548571,
        }
    }
}
