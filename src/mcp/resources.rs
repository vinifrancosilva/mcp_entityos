use crate::models::entity::Entity;
use crate::models::entity_relation::RelationType;
use crate::services::search_service::SearchService;
use crate::services::type_service::TypeService;
use serde_json::json;
use std::sync::{Arc, RwLock};

pub async fn ontology_resource(type_service: &TypeService) -> String {
    let types = match type_service.list_all().await {
        Ok(t) => t,
        Err(e) => return json!({"error": e.to_string()}).to_string(),
    };

    let relation_types = RelationType::all_str();

    let knowledge_types: Vec<_> = types
        .iter()
        .filter(|t| t.category == "knowledge")
        .map(|t| &t.name)
        .collect();

    let operational_types: Vec<_> = types
        .iter()
        .filter(|t| t.category == "operational")
        .map(|t| &t.name)
        .collect();

    serde_json::to_string_pretty(&json!({
        "categories": {
            "knowledge": {
                "description": "Informational entities (notes, recipes, articles, etc.)",
                "types": knowledge_types
            },
            "operational": {
                "description": "Actionable entities (tasks, projects, goals, etc.)",
                "types": operational_types
            }
        },
        "relation_types": relation_types,
        "entity_types": types.iter().map(|t| json!({
            "name": t.name,
            "category": t.category,
            "description": t.description,
            "schema": t.schema_json
        })).collect::<Vec<_>>()
    }))
    .unwrap_or_default()
}

pub async fn types_resource(type_service: &TypeService) -> String {
    let types = match type_service.list_all().await {
        Ok(t) => t,
        Err(e) => return json!({"error": e.to_string()}).to_string(),
    };

    serde_json::to_string_pretty(&types).unwrap_or_default()
}

pub async fn schema_resource(type_service: &TypeService) -> String {
    let types = match type_service.list_all().await {
        Ok(t) => t,
        Err(e) => return json!({"error": e.to_string()}).to_string(),
    };

    let schemas: Vec<_> = types
        .iter()
        .map(|t| {
            json!({
                "name": t.name,
                "category": t.category,
                "schema": t.schema_json
            })
        })
        .collect();

    serde_json::to_string_pretty(&schemas).unwrap_or_default()
}

pub async fn recent_resource(search_service: &SearchService) -> String {
    match search_service.list_recent(20).await {
        Ok(entities) => serde_json::to_string_pretty(&entities).unwrap_or_default(),
        Err(e) => json!({"error": e.to_string()}).to_string(),
    }
}

pub async fn graph_resource(type_service: &TypeService, search_service: &SearchService) -> String {
    let types = type_service.list_all().await.ok();
    let recent = search_service.list_recent(100).await.ok();

    let type_count = types.as_ref().map(|t| t.len()).unwrap_or(0);
    let entity_count = recent.as_ref().map(|r| r.len()).unwrap_or(0);

    serde_json::to_string_pretty(&json!({
        "entity_types": type_count,
        "recent_entities": entity_count,
        "entity_types_list": types.map(|t| t.iter().map(|tt| json!({
            "name": tt.name,
            "category": tt.category
        })).collect::<Vec<_>>()),
        "tip": "Run search_entities with broader queries to discover more entities and relations"
    }))
    .unwrap_or_default()
}

pub async fn context_resource(
    search_service: &SearchService,
    current_domain: &Arc<RwLock<Option<Entity>>>,
) -> String {
    let available_domains = search_service
        .list_by_type_name("Domain", 100)
        .await
        .map(|entities| {
            entities
                .iter()
                .map(|e| json!({"title": e.title}))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let domain = current_domain.read();
    let (scope, current) = match domain {
        Ok(guard) => match &*guard {
            Some(entity) => ("domain", Some(entity.title.clone())),
            None => ("graph", None),
        },
        Err(_) => ("graph", None),
    };

    serde_json::to_string_pretty(&json!({
        "scope": scope,
        "current_domain": current,
        "available_domains": available_domains,
    }))
    .unwrap_or_default()
}
