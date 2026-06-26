pub mod prompts;
pub mod resources;
pub mod tools;

use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler, handler::server::wrapper::Parameters,
    model::*, service::RequestContext, tool, tool_handler, tool_router,
};
use serde_json::json;

use crate::models::entity::{CreateEntityParams, Entity};
use crate::models::entity_relation::{CreateRelationParams, RelationType};
use crate::models::entity_type::CreateEntityTypeParams;
use crate::services::entity_service::EntityService;
use crate::services::relation_service::RelationService;
use crate::services::search_service::SearchService;
use crate::services::type_service::TypeService;
use std::str::FromStr;
use std::sync::{Arc, RwLock};

use tools::{
    CreateEntityToolParams, CreateEntityTypeToolParams, CreateRelationToolParams,
    DeleteEntityParams, GetEntityParams, GetRelatedEntitiesParams, RemoveRelationParams,
    SearchEntitiesParams, SelectDomainParams, SwitchDomainParams, UpdateEntityToolParams,
    UpdateEntityTypeToolParams, UpsertEntityParams, internal_error, json_result_safe,
};

pub struct McpServer {
    pub entity_service: EntityService,
    pub relation_service: RelationService,
    pub search_service: SearchService,
    pub type_service: TypeService,
    /// Session-scoped domain state.
    ///
    /// Streamable HTTP creates one handler instance per MCP session. Our manual
    /// Clone impl intentionally resets this field so each session gets isolated
    /// domain scope while the underlying services remain shared.
    pub current_domain: Arc<RwLock<Option<Entity>>>,
}

impl Clone for McpServer {
    fn clone(&self) -> Self {
        Self {
            entity_service: self.entity_service.clone(),
            relation_service: self.relation_service.clone(),
            search_service: self.search_service.clone(),
            type_service: self.type_service.clone(),
            current_domain: Arc::new(RwLock::new(None)),
        }
    }
}

fn text_result(json: String) -> CallToolResult {
    CallToolResult::success(vec![Content::text(json)])
}

#[tool_router]
impl McpServer {
    #[tool(description = "Retrieve a specific entity by ID, including its relations and type")]
    pub async fn get_entity(
        &self,
        Parameters(params): Parameters<GetEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        let id: uuid::Uuid = params
            .entity_id
            .parse()
            .map_err(|_| internal_error("Invalid entity_id UUID format"))?;

        let result = self
            .entity_service
            .get_by_id(id)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        match result {
            Some(entity_with_relations) => {
                Ok(text_result(json_result_safe(&entity_with_relations)))
            }
            None => Err(internal_error("Entity not found")),
        }
    }

    #[tool(
        description = "Search entities by text and semantic similarity. When a domain is active, results are scoped to entities related to that domain"
    )]
    pub async fn search_entities(
        &self,
        Parameters(params): Parameters<SearchEntitiesParams>,
    ) -> Result<CallToolResult, McpError> {
        let limit = params.limit.unwrap_or(10).min(50);

        let results = self
            .search_service
            .search(
                &params.query,
                params.type_name.as_deref(),
                params.category.as_deref(),
                limit,
            )
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        let domain_id = self
            .current_domain
            .read()
            .map_err(|e| internal_error(e.to_string()))?
            .as_ref()
            .map(|d| d.id);

        match domain_id {
            Some(domain_id) => {
                let related = self
                    .relation_service
                    .get_related_entities(domain_id, None, "both", 1, 200)
                    .await
                    .map_err(|e| internal_error(e.to_string()))?;

                let domain_related_ids: std::collections::HashSet<uuid::Uuid> =
                    related.iter().map(|r| r.id).collect();

                let filtered: Vec<_> = results
                    .into_iter()
                    .filter(|e| domain_related_ids.contains(&e.id))
                    .collect();

                Ok(text_result(json_result_safe(&filtered)))
            }
            None => Ok(text_result(json_result_safe(&results))),
        }
    }

    #[tool(
        description = "Create a new entity of a given type. When a domain is active, automatically creates a belongs_to relation to the domain"
    )]
    pub async fn create_entity(
        &self,
        Parameters(params): Parameters<CreateEntityToolParams>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .entity_service
            .create(CreateEntityParams {
                type_name: params.type_name.clone(),
                title: params.title.clone(),
                content_json: params.content,
                metadata_json: params.metadata,
            })
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        let domain_opt = {
            let guard = self
                .current_domain
                .read()
                .map_err(|e| internal_error(e.to_string()))?;
            guard.clone()
        };

        match domain_opt {
            Some(ref domain_entity) => {
                let relation_result = self
                    .relation_service
                    .create(CreateRelationParams {
                        source_entity_id: result.id,
                        target_entity_id: domain_entity.id,
                        relation_type: RelationType::BelongsTo,
                    })
                    .await;

                if let Err(e) = relation_result {
                    tracing::warn!(
                        entity_id = %result.id,
                        domain_id = %domain_entity.id,
                        error = %e,
                        "Failed to create belongs_to relation on entity creation"
                    );
                }

                Ok(text_result(
                    json!({
                        "entity": &result,
                        "auto_related_to_domain": true,
                        "domain": domain_entity.title
                    })
                    .to_string(),
                ))
            }
            None => Ok(text_result(json_result_safe(&result))),
        }
    }

    #[tool(description = "Update an existing entity. Only provided fields are changed")]
    pub async fn update_entity(
        &self,
        Parameters(params): Parameters<UpdateEntityToolParams>,
    ) -> Result<CallToolResult, McpError> {
        let id: uuid::Uuid = params
            .entity_id
            .parse()
            .map_err(|_| internal_error("Invalid entity_id UUID format"))?;

        let result = self
            .entity_service
            .update(id, params.content, params.metadata)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        match result {
            Some(entity) => Ok(text_result(json_result_safe(&entity))),
            None => Err(internal_error("Entity not found")),
        }
    }

    #[tool(
        description = "Search for an existing entity by title and type, update if found, create if not"
    )]
    pub async fn upsert_entity(
        &self,
        Parameters(params): Parameters<UpsertEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        let existing = self
            .search_service
            .search(&params.title, Some(&params.type_name), None, 1)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        if let Some(entity) = existing.into_iter().next() {
            let updated = self
                .entity_service
                .update(entity.id, params.content, params.metadata)
                .await
                .map_err(|e| internal_error(e.to_string()))?;

            Ok(text_result(json_result_safe(&updated)))
        } else {
            let created = self
                .entity_service
                .create(CreateEntityParams {
                    type_name: params.type_name.clone(),
                    title: params.title.clone(),
                    content_json: params.content,
                    metadata_json: params.metadata,
                })
                .await
                .map_err(|e| internal_error(e.to_string()))?;

            Ok(text_result(json_result_safe(&created)))
        }
    }

    #[tool(description = "Delete an entity by ID")]
    pub async fn delete_entity(
        &self,
        Parameters(params): Parameters<DeleteEntityParams>,
    ) -> Result<CallToolResult, McpError> {
        let id: uuid::Uuid = params
            .entity_id
            .parse()
            .map_err(|_| internal_error("Invalid entity_id UUID format"))?;

        let deleted = self
            .entity_service
            .delete(id)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        if deleted {
            Ok(text_result(
                json!({"status": "deleted", "entity_id": params.entity_id}).to_string(),
            ))
        } else {
            Err(internal_error("Entity not found"))
        }
    }

    #[tool(description = "Create a relationship between two entities")]
    pub async fn create_relation(
        &self,
        Parameters(params): Parameters<CreateRelationToolParams>,
    ) -> Result<CallToolResult, McpError> {
        let source_id: uuid::Uuid = params
            .source_entity_id
            .parse()
            .map_err(|_| internal_error("Invalid source_entity_id UUID format"))?;
        let target_id: uuid::Uuid = params
            .target_entity_id
            .parse()
            .map_err(|_| internal_error("Invalid target_entity_id UUID format"))?;

        let relation_type = RelationType::from_str(&params.relation_type)
            .map_err(|e| internal_error(e.to_string()))?;

        let result = self
            .relation_service
            .create(CreateRelationParams {
                source_entity_id: source_id,
                target_entity_id: target_id,
                relation_type,
            })
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        Ok(text_result(json_result_safe(&result)))
    }

    #[tool(description = "Remove a relationship by ID")]
    pub async fn remove_relation(
        &self,
        Parameters(params): Parameters<RemoveRelationParams>,
    ) -> Result<CallToolResult, McpError> {
        let id: uuid::Uuid = params
            .relation_id
            .parse()
            .map_err(|_| internal_error("Invalid relation_id UUID format"))?;

        let deleted = self
            .relation_service
            .delete(id)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        if deleted {
            Ok(text_result(
                json!({"status": "deleted", "relation_id": params.relation_id}).to_string(),
            ))
        } else {
            Err(internal_error("Relation not found"))
        }
    }

    #[tool(
        description = "Get entities related to a given entity through the relationship graph. Supports direction filtering, depth-limited recursive traversal, and relation type filtering"
    )]
    pub async fn get_related_entities(
        &self,
        Parameters(params): Parameters<GetRelatedEntitiesParams>,
    ) -> Result<CallToolResult, McpError> {
        let id: uuid::Uuid = params
            .entity_id
            .parse()
            .map_err(|_| internal_error("Invalid entity_id UUID format"))?;

        let relation_type = params
            .relation_type
            .map(|s| RelationType::from_str(&s))
            .transpose()
            .map_err(|e| internal_error(e.to_string()))?;

        let results = self
            .relation_service
            .get_related_entities(
                id,
                relation_type,
                &params.direction,
                params.depth,
                params.limit,
            )
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        Ok(text_result(json_result_safe(&results)))
    }

    #[tool(description = "List all available entity types with their categories and schemas")]
    pub async fn list_entity_types(&self) -> Result<CallToolResult, McpError> {
        let types = self
            .type_service
            .list_all()
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        Ok(text_result(json_result_safe(&types)))
    }

    #[tool(description = "Create a new entity type with optional JSON Schema for validation")]
    pub async fn create_entity_type(
        &self,
        Parameters(params): Parameters<CreateEntityTypeToolParams>,
    ) -> Result<CallToolResult, McpError> {
        let result = self
            .type_service
            .create(CreateEntityTypeParams {
                name: params.name.clone(),
                category: params.category.clone(),
                description: params.description,
                schema_json: params.schema,
            })
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        Ok(text_result(json_result_safe(&result)))
    }

    #[tool(description = "Update an existing entity type's description and/or schema")]
    pub async fn update_entity_type(
        &self,
        Parameters(params): Parameters<UpdateEntityTypeToolParams>,
    ) -> Result<CallToolResult, McpError> {
        let id: uuid::Uuid = params
            .type_id
            .parse()
            .map_err(|_| internal_error("Invalid type_id UUID format"))?;

        let result = self
            .type_service
            .update(id, params.description.as_deref(), params.schema.as_ref())
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        match result {
            Some(entity_type) => Ok(text_result(json_result_safe(&entity_type))),
            None => Err(internal_error("Entity type not found")),
        }
    }

    #[tool(
        description = "Select a Domain entity as the current session scope. Use 'graph' to return to unrestricted graph scope"
    )]
    pub async fn select_domain(
        &self,
        Parameters(params): Parameters<SelectDomainParams>,
    ) -> Result<CallToolResult, McpError> {
        if params.domain == "graph" {
            *self
                .current_domain
                .write()
                .map_err(|e| internal_error(e.to_string()))? = None;
            return Ok(text_result(
                json!({"scope": "graph", "message": "Switched to graph scope"}).to_string(),
            ));
        }

        let results = self
            .search_service
            .search(&params.domain, Some("Domain"), None, 1)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        match results.into_iter().next() {
            Some(domain_entity) => {
                let title = domain_entity.title.clone();
                *self
                    .current_domain
                    .write()
                    .map_err(|e| internal_error(e.to_string()))? = Some(domain_entity);
                Ok(text_result(
                    json!({"scope": "domain", "current_domain": title}).to_string(),
                ))
            }
            None => Err(internal_error(format!(
                "Domain '{}' not found",
                params.domain
            ))),
        }
    }

    #[tool(description = "List all Domain entities ordered by title")]
    pub async fn list_domains(&self) -> Result<CallToolResult, McpError> {
        let domains = self
            .search_service
            .list_by_type_name("Domain", 200)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        let result: Vec<serde_json::Value> = domains
            .iter()
            .map(|e| json!({"id": e.id.to_string(), "title": e.title}))
            .collect();

        Ok(text_result(json_result_safe(&result)))
    }

    #[tool(
        description = "Switch the current session scope to a Domain or back to the graph. Use 'graph' to return to unrestricted graph scope"
    )]
    pub async fn switch_domain(
        &self,
        Parameters(params): Parameters<SwitchDomainParams>,
    ) -> Result<CallToolResult, McpError> {
        if params.domain == "graph" {
            *self
                .current_domain
                .write()
                .map_err(|e| internal_error(e.to_string()))? = None;
            return Ok(text_result(json!({"scope": "graph"}).to_string()));
        }

        let results = self
            .search_service
            .search(&params.domain, Some("Domain"), None, 1)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        match results.into_iter().next() {
            Some(domain_entity) => {
                let title = domain_entity.title.clone();
                *self
                    .current_domain
                    .write()
                    .map_err(|e| internal_error(e.to_string()))? = Some(domain_entity);
                Ok(text_result(
                    json!({"scope": "domain", "current_domain": title}).to_string(),
                ))
            }
            None => Err(internal_error(format!(
                "Domain '{}' not found",
                params.domain
            ))),
        }
    }

    #[tool(
        description = "Get the current session context including scope, active domain, and available domains"
    )]
    pub async fn get_domain_context(&self) -> Result<CallToolResult, McpError> {
        let available_domains = self
            .search_service
            .list_by_type_name("Domain", 100)
            .await
            .map_err(|e| internal_error(e.to_string()))?;

        let available: Vec<serde_json::Value> = available_domains
            .iter()
            .map(|e| json!({"id": e.id.to_string(), "title": e.title}))
            .collect();

        let guard = self
            .current_domain
            .read()
            .map_err(|e| internal_error(e.to_string()))?;

        match &*guard {
            Some(entity) => Ok(text_result(
                json!({
                    "scope": "domain",
                    "current_domain": entity.title,
                    "available_domains": available,
                })
                .to_string(),
            )),
            None => Ok(text_result(
                json!({
                    "scope": "graph",
                    "current_domain": null,
                    "available_domains": available,
                })
                .to_string(),
            )),
        }
    }
}

#[tool_handler]
impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(Implementation::new("EntityOS", "0.1.0"))
        .with_instructions("Use EntityOS to persist and retrieve knowledge through entities, types, and relationships. Search before creating to avoid duplicates.")
    }
    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        Ok(ListResourcesResult {
            resources: vec![
                RawResource::new("entity://ontology", "ontology")
                    .with_description("EntityOS ontology — types, categories, and relation kinds")
                    .no_annotation(),
                RawResource::new("entity://types", "types")
                    .with_description("All entity types with their schemas")
                    .no_annotation(),
                RawResource::new("entity://schema", "schema")
                    .with_description("Domain schemas for all entity types")
                    .no_annotation(),
                RawResource::new("entity://recent", "recent")
                    .with_description("Recently modified entities")
                    .no_annotation(),
                RawResource::new("entity://graph", "graph")
                    .with_description("Graph overview and statistics")
                    .no_annotation(),
                RawResource::new("entity://context", "context")
                    .with_description("Current session scope, active domain, and available domains")
                    .no_annotation(),
            ],
            next_cursor: None,
            meta: None,
        })
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, McpError> {
        let content = match request.uri.as_str() {
            "entity://ontology" => resources::ontology_resource(&self.type_service).await,
            "entity://types" => resources::types_resource(&self.type_service).await,
            "entity://schema" => resources::schema_resource(&self.type_service).await,
            "entity://recent" => resources::recent_resource(&self.search_service).await,
            "entity://graph" => {
                resources::graph_resource(&self.type_service, &self.search_service).await
            }
            "entity://context" => {
                resources::context_resource(&self.search_service, &self.current_domain).await
            }
            _ => {
                return Err(McpError::resource_not_found(
                    "resource_not_found",
                    Some(json!({"uri": request.uri})),
                ));
            }
        };

        Ok(ReadResourceResult::new(vec![ResourceContents::text(
            &content,
            &request.uri,
        )]))
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, McpError> {
        Ok(ListResourceTemplatesResult {
            resource_templates: vec![],
            next_cursor: None,
            meta: None,
        })
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, McpError> {
        Ok(ListPromptsResult {
            prompts: vec![Prompt::new(
                "entityos_guide",
                Some("Get guidance on how to use EntityOS effectively"),
                Some(vec![]),
            )],
            next_cursor: None,
            meta: None,
        })
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResult, McpError> {
        match request.name.as_str() {
            "entityos_guide" => {
                let content = prompts::guide_prompt(&self.type_service).await;
                Ok(GetPromptResult::new(vec![PromptMessage::new_text(
                    PromptMessageRole::User,
                    content,
                )]))
            }
            _ => Err(McpError::invalid_request(
                "prompt_not_found",
                Some(json!({"name": request.name})),
            )),
        }
    }
}
