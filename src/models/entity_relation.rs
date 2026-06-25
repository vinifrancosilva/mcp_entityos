use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

/// Valid relation types for entity relationships.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationType {
    /// Indicates one entity is a sub-component or part of another.
    BelongsTo,
    /// Indicates one entity references or cites another.
    References,
    /// Indicates one entity depends on another for completion or context.
    DependsOn,
    /// Indicates one entity supports or enables another.
    Supports,
    /// Indicates one entity uses or consumes another.
    Uses,
    /// Indicates a generic relationship between two entities.
    RelatedTo,
    /// Indicates one entity was generated or created from another.
    GeneratedFrom,
    /// Indicates one entity is conceptually derived from another.
    DerivedFrom,
    /// Indicates one entity blocks or obstructs another.
    Blocks,
    /// Indicates one entity implements or fulfills another.
    Implements,
}

impl RelationType {
    /// Returns all valid relation types as a static slice.
    pub fn all() -> &'static [RelationType] {
        &[
            RelationType::BelongsTo,
            RelationType::References,
            RelationType::DependsOn,
            RelationType::Supports,
            RelationType::Uses,
            RelationType::RelatedTo,
            RelationType::GeneratedFrom,
            RelationType::DerivedFrom,
            RelationType::Blocks,
            RelationType::Implements,
        ]
    }

    /// Returns all valid relation type names as string slices.
    pub fn all_str() -> &'static [&'static str] {
        &[
            "belongs_to",
            "references",
            "depends_on",
            "supports",
            "uses",
            "related_to",
            "generated_from",
            "derived_from",
            "blocks",
            "implements",
        ]
    }
}

impl fmt::Display for RelationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = serde_json::to_value(self)
            .ok()
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_default();
        write!(f, "{}", s)
    }
}

/// Error returned when parsing an invalid relation type string.
#[derive(Debug)]
pub struct InvalidRelationType {
    pub found: String,
}

impl fmt::Display for InvalidRelationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid relation type '{}'. valid types: {}",
            self.found,
            RelationType::all_str().join(", ")
        )
    }
}

impl std::error::Error for InvalidRelationType {}

impl FromStr for RelationType {
    type Err = InvalidRelationType;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "belongs_to" => Ok(RelationType::BelongsTo),
            "references" => Ok(RelationType::References),
            "depends_on" => Ok(RelationType::DependsOn),
            "supports" => Ok(RelationType::Supports),
            "uses" => Ok(RelationType::Uses),
            "related_to" => Ok(RelationType::RelatedTo),
            "generated_from" => Ok(RelationType::GeneratedFrom),
            "derived_from" => Ok(RelationType::DerivedFrom),
            "blocks" => Ok(RelationType::Blocks),
            "implements" => Ok(RelationType::Implements),
            _ => Err(InvalidRelationType {
                found: s.to_string(),
            }),
        }
    }
}

// --- sqlx Postgres compatibility (column is TEXT) ---

impl sqlx::Type<sqlx::Postgres> for RelationType {
    fn type_info() -> <sqlx::Postgres as sqlx::Database>::TypeInfo {
        <String as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl sqlx::Encode<'_, sqlx::Postgres> for RelationType {
    fn encode_by_ref(
        &self,
        buf: &mut sqlx::postgres::PgArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Send + Sync>> {
        <String as sqlx::Encode<'_, sqlx::Postgres>>::encode_by_ref(&self.to_string(), buf)
    }

    fn encode(
        self,
        buf: &mut sqlx::postgres::PgArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, Box<dyn std::error::Error + Send + Sync>> {
        <String as sqlx::Encode<'_, sqlx::Postgres>>::encode(self.to_string(), buf)
    }

    fn produces(&self) -> Option<<sqlx::Postgres as sqlx::Database>::TypeInfo> {
        <String as sqlx::Encode<'_, sqlx::Postgres>>::produces(&self.to_string())
    }

    fn size_hint(&self) -> usize {
        <String as sqlx::Encode<'_, sqlx::Postgres>>::size_hint(&self.to_string())
    }
}

impl sqlx::Decode<'_, sqlx::Postgres> for RelationType {
    fn decode(
        value: <sqlx::Postgres as sqlx::Database>::ValueRef<'_>,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let s = <String as sqlx::Decode<'_, sqlx::Postgres>>::decode(value)?;
        Ok(RelationType::from_str(&s)?)
    }
}

// --- EntityRelation model ---

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct EntityRelation {
    pub id: Uuid,
    pub source_entity_id: Uuid,
    pub target_entity_id: Uuid,
    pub relation_type: RelationType,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CreateRelationParams {
    pub source_entity_id: Uuid,
    pub target_entity_id: Uuid,
    pub relation_type: RelationType,
}
