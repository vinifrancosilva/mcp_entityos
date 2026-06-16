use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct EntityType {
    pub id: Uuid,
    pub name: String,
    pub category: String,
    pub description: String,
    pub schema_json: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateEntityTypeParams {
    pub name: String,
    pub category: String,
    pub description: Option<String>,
    pub schema_json: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEntityTypeParams {
    pub type_id: Uuid,
    pub description: Option<String>,
    pub schema_json: Option<serde_json::Value>,
}
