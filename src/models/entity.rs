use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Entity {
    pub id: Uuid,
    pub type_id: Uuid,
    pub title: String,
    pub content_json: serde_json::Value,
    pub metadata_json: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateEntityParams {
    pub type_name: String,
    pub title: String,
    pub content_json: Option<serde_json::Value>,
    pub metadata_json: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEntityParams {
    pub entity_id: Uuid,
    pub content_json: Option<serde_json::Value>,
    pub metadata_json: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct EntityWithRelations {
    #[serde(flatten)]
    pub entity: Entity,
    pub relations: Vec<super::entity_relation::EntityRelation>,
    pub entity_type: Option<super::entity_type::EntityType>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct RelatedEntity {
    pub id: Uuid,
    pub type_id: Uuid,
    pub title: String,
    pub content_json: serde_json::Value,
    pub metadata_json: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub relation_type: super::entity_relation::RelationType,
    pub depth: i32,
    pub direction: String,
}
