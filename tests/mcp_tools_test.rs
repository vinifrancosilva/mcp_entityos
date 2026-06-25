use mcp_entityos::mcp::{self, tools};
use mcp_entityos::repositories::entity_repository::EntityRepository;
use mcp_entityos::repositories::relation_repository::RelationRepository;
use mcp_entityos::repositories::type_repository::TypeRepository;
use mcp_entityos::services::embedding_service::EmbeddingService;
use mcp_entityos::services::entity_service::EntityService;
use mcp_entityos::services::relation_service::RelationService;
use mcp_entityos::services::search_service::SearchService;
use mcp_entityos::services::type_service::TypeService;

use rmcp::handler::server::wrapper::Parameters;
use std::sync::{Arc, RwLock};

mod common;

fn empty_embedding_service() -> EmbeddingService {
    EmbeddingService::new("", "text-embedding-3-small")
}

fn build_server(pool: &sqlx::PgPool) -> mcp::McpServer {
    let type_repo = TypeRepository::new(pool.clone());
    let entity_repo = EntityRepository::new(pool.clone());
    let relation_repo = RelationRepository::new(pool.clone());
    let embedding_service = empty_embedding_service();

    mcp::McpServer {
        entity_service: EntityService::new(
            entity_repo.clone(),
            type_repo.clone(),
            relation_repo.clone(),
            embedding_service.clone(),
        ),
        relation_service: RelationService::new(relation_repo.clone(), entity_repo.clone()),
        search_service: SearchService::new(entity_repo.clone(), embedding_service.clone()),
        type_service: TypeService::new(type_repo.clone()),
        current_domain: Arc::new(RwLock::new(None)),
    }
}

fn extract_text(result: &rmcp::model::CallToolResult) -> String {
    result.content[0].as_text().unwrap().text.clone()
}

fn parse_json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

#[tokio::test]
async fn test_list_entity_types() {
    let pool = common::test_pool().await;
    let server = build_server(&pool);

    let result = server.list_entity_types().await.unwrap();
    let text = extract_text(&result);
    assert!(text.contains("task"));
    assert!(text.contains("note"));
}

#[tokio::test]
async fn test_create_entity_type() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let server = build_server(&pool);

    let result = server
        .create_entity_type(Parameters(tools::CreateEntityTypeToolParams {
            name: "custom_type".into(),
            category: "knowledge".into(),
            description: Some("Custom test type".into()),
            schema: None,
        }))
        .await
        .unwrap();

    let text = extract_text(&result);
    assert!(text.contains("custom_type"));
}

#[tokio::test]
async fn test_create_and_get_entity() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let server = build_server(&pool);

    let create_result = server
        .create_entity(Parameters(tools::CreateEntityToolParams {
            type_name: "task".into(),
            title: "Integration Test Task".into(),
            content: Some(serde_json::json!({"status": "in_progress"})),
            metadata: Some(serde_json::json!({"importance": 10})),
        }))
        .await
        .unwrap();

    let text = extract_text(&create_result);
    let parsed = parse_json(&text);
    let entity_id = parsed["id"].as_str().unwrap().to_string();

    let get_result = server
        .get_entity(Parameters(tools::GetEntityParams { entity_id }))
        .await
        .unwrap();

    let get_text = extract_text(&get_result);
    assert!(get_text.contains("Integration Test Task"));
    assert!(get_text.contains("in_progress"));
}

#[tokio::test]
async fn test_get_entity_not_found() {
    let pool = common::test_pool().await;
    let server = build_server(&pool);

    let result = server
        .get_entity(Parameters(tools::GetEntityParams {
            entity_id: "00000000-0000-0000-0000-000000000000".into(),
        }))
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_search_entities() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let server = build_server(&pool);

    server
        .create_entity(Parameters(tools::CreateEntityToolParams {
            type_name: "note".into(),
            title: "Searchable Note".into(),
            content: Some(serde_json::json!({"body": "unique search term"})),
            metadata: None,
        }))
        .await
        .unwrap();

    let result = server
        .search_entities(Parameters(tools::SearchEntitiesParams {
            query: "unique search term".into(),
            type_name: None,
            category: None,
            limit: None,
        }))
        .await
        .unwrap();

    let text = extract_text(&result);
    assert!(text.contains("Searchable Note"));
}

#[tokio::test]
async fn test_update_entity() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let server = build_server(&pool);

    let create_result = server
        .create_entity(Parameters(tools::CreateEntityToolParams {
            type_name: "note".into(),
            title: "Update Me".into(),
            content: Some(serde_json::json!({"v": 1})),
            metadata: None,
        }))
        .await
        .unwrap();

    let parsed = parse_json(&extract_text(&create_result));
    let entity_id = parsed["id"].as_str().unwrap().to_string();

    let update_result = server
        .update_entity(Parameters(tools::UpdateEntityToolParams {
            entity_id,
            content: Some(serde_json::json!({"v": 2})),
            metadata: None,
        }))
        .await
        .unwrap();

    let text = extract_text(&update_result);
    assert!(text.contains("\"v\": 2"));
}

#[tokio::test]
async fn test_upsert_entity_creates_then_updates() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let server = build_server(&pool);

    let result1 = server
        .upsert_entity(Parameters(tools::UpsertEntityParams {
            type_name: "task".into(),
            title: "Upsert Test".into(),
            content: Some(serde_json::json!({"v": 1})),
            metadata: None,
        }))
        .await
        .unwrap();

    let text1 = extract_text(&result1);
    assert!(text1.contains("\"v\": 1"));

    let result2 = server
        .upsert_entity(Parameters(tools::UpsertEntityParams {
            type_name: "task".into(),
            title: "Upsert Test".into(),
            content: Some(serde_json::json!({"v": 2})),
            metadata: None,
        }))
        .await
        .unwrap();

    let text2 = extract_text(&result2);
    assert!(text2.contains("\"v\": 2"));
}

#[tokio::test]
async fn test_create_and_remove_relation() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let server = build_server(&pool);

    let e1 = server
        .create_entity(Parameters(tools::CreateEntityToolParams {
            type_name: "task".into(),
            title: "Rel Source".into(),
            content: None,
            metadata: None,
        }))
        .await
        .unwrap();

    let e2 = server
        .create_entity(Parameters(tools::CreateEntityToolParams {
            type_name: "task".into(),
            title: "Rel Target".into(),
            content: None,
            metadata: None,
        }))
        .await
        .unwrap();

    let id1 = parse_json(&extract_text(&e1));
    let id2 = parse_json(&extract_text(&e2));

    let rel_result = server
        .create_relation(Parameters(tools::CreateRelationToolParams {
            source_entity_id: id1["id"].as_str().unwrap().into(),
            target_entity_id: id2["id"].as_str().unwrap().into(),
            relation_type: "blocks".into(),
        }))
        .await
        .unwrap();

    let rel_parsed = parse_json(&extract_text(&rel_result));
    let rel_id = rel_parsed["id"].as_str().unwrap().to_string();

    let remove_result = server
        .remove_relation(Parameters(tools::RemoveRelationParams {
            relation_id: rel_id,
        }))
        .await
        .unwrap();

    let remove_text = extract_text(&remove_result);
    assert!(remove_text.contains("deleted"));
}

#[tokio::test]
async fn test_update_entity_type() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let server = build_server(&pool);

    let create_result = server
        .create_entity_type(Parameters(tools::CreateEntityTypeToolParams {
            name: "updatable_type".into(),
            category: "knowledge".into(),
            description: Some("old description".into()),
            schema: None,
        }))
        .await
        .unwrap();

    let parsed = parse_json(&extract_text(&create_result));
    let type_id = parsed["id"].as_str().unwrap().to_string();

    let update_result = server
        .update_entity_type(Parameters(tools::UpdateEntityTypeToolParams {
            type_id,
            description: Some("new description".into()),
            schema: None,
        }))
        .await
        .unwrap();

    let text = extract_text(&update_result);
    assert!(text.contains("new description"));
}
