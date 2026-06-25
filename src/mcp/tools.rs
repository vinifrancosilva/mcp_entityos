use rmcp::{ErrorData as McpError, schemars};
use serde::Deserialize;
use serde_json::json;

pub fn internal_error(msg: impl Into<String>) -> McpError {
    let msg: String = msg.into();
    McpError::internal_error("internal_error", Some(json!({"error": msg})))
}

pub fn json_result(value: &impl serde::Serialize) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(value)
}

pub fn json_result_safe(value: &impl serde::Serialize) -> String {
    json_result(value).unwrap_or_else(|_| "{}".to_string())
}

// ---------- Tool parameter structs ----------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetEntityParams {
    #[schemars(description = "UUID of the entity to retrieve")]
    pub entity_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchEntitiesParams {
    #[schemars(description = "Search query text")]
    pub query: String,
    #[schemars(description = "Filter by entity type name (e.g. 'task', 'note')")]
    pub type_name: Option<String>,
    #[schemars(description = "Filter by category: 'knowledge' or 'operational'")]
    pub category: Option<String>,
    #[schemars(description = "Maximum number of results (default 10)")]
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateEntityToolParams {
    #[schemars(description = "Entity type name (e.g. 'task', 'note', 'recipe')")]
    pub type_name: String,
    #[schemars(description = "Human-readable title")]
    pub title: String,
    #[schemars(description = "Domain-specific content as JSON")]
    pub content: Option<serde_json::Value>,
    #[schemars(description = "Operational metadata (tags, importance, source)")]
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateEntityToolParams {
    #[schemars(description = "UUID of the entity to update")]
    pub entity_id: String,
    #[schemars(description = "New domain-specific content (merged with existing)")]
    pub content: Option<serde_json::Value>,
    #[schemars(description = "New metadata (merged with existing)")]
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct UpsertEntityParams {
    #[schemars(description = "Entity type name")]
    pub type_name: String,
    #[schemars(description = "Human-readable title")]
    pub title: String,
    #[schemars(description = "Domain-specific content as JSON")]
    pub content: Option<serde_json::Value>,
    #[schemars(description = "Operational metadata")]
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateRelationToolParams {
    #[schemars(description = "UUID of the source entity")]
    pub source_entity_id: String,
    #[schemars(description = "UUID of the target entity")]
    pub target_entity_id: String,
    #[schemars(description = "Relation type (belongs_to, references, depends_on, etc.)")]
    pub relation_type: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RemoveRelationParams {
    #[schemars(description = "UUID of the relation to remove")]
    pub relation_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListEntityTypesParams;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateEntityTypeToolParams {
    #[schemars(description = "Unique type name (e.g. 'task', 'recipe')")]
    pub name: String,
    #[schemars(description = "Category: 'knowledge' or 'operational'")]
    pub category: String,
    #[schemars(description = "Description of the entity type")]
    pub description: Option<String>,
    #[schemars(description = "JSON Schema for validating entity content")]
    pub schema: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct UpdateEntityTypeToolParams {
    #[schemars(description = "UUID of the entity type to update")]
    pub type_id: String,
    #[schemars(description = "New description")]
    pub description: Option<String>,
    #[schemars(description = "New JSON Schema")]
    pub schema: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DeleteEntityParams {
    #[schemars(description = "UUID of the entity to delete")]
    pub entity_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetRelatedEntitiesParams {
    #[schemars(description = "UUID of the entity to find relations for")]
    pub entity_id: String,
    #[schemars(description = "Filter by relation type (belongs_to, references, depends_on, etc.)")]
    pub relation_type: Option<String>,
    #[schemars(description = "Traversal direction: 'outgoing', 'incoming', or 'both'")]
    #[serde(default = "default_direction")]
    pub direction: String,
    #[schemars(description = "Maximum traversal depth (1 = direct neighbors only)")]
    #[serde(default = "default_depth")]
    pub depth: u32,
    #[schemars(description = "Maximum number of results")]
    #[serde(default = "default_limit")]
    pub limit: usize,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SelectDomainParams {
    #[schemars(
        description = "Title of the Domain entity to select, or 'graph' to switch to unrestricted graph scope"
    )]
    pub domain: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListDomainsParams;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SwitchDomainParams {
    #[schemars(
        description = "Domain title to switch to, or 'graph' to return to unrestricted graph scope"
    )]
    pub domain: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetDomainContextParams;

fn default_direction() -> String {
    "both".to_string()
}

fn default_depth() -> u32 {
    1
}

fn default_limit() -> usize {
    100
}
