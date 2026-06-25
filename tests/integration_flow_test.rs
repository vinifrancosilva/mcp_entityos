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

fn build_server(pool: &sqlx::PgPool) -> mcp::McpServer {
    let type_repo = TypeRepository::new(pool.clone());
    let entity_repo = EntityRepository::new(pool.clone());
    let relation_repo = RelationRepository::new(pool.clone());
    let embedding_service = EmbeddingService::new("", "text-embedding-3-small");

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
async fn test_full_entity_lifecycle() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let server = build_server(&pool);

    // 1. List entity types
    let types_result = server.list_entity_types().await.unwrap();
    let types_text = extract_text(&types_result);
    assert!(types_text.contains("task"));
    assert!(types_text.contains("project"));

    // 2. Create entity
    let create_result = server
        .create_entity(Parameters(tools::CreateEntityToolParams {
            type_name: "task".into(),
            title: "Complete Project Alpha".into(),
            content: Some(serde_json::json!({
                "status": "pending",
                "priority": "high",
                "due_date": "2026-12-31"
            })),
            metadata: Some(serde_json::json!({"tags": ["urgent", "project-alpha"]})),
        }))
        .await
        .unwrap();
    let task_json = parse_json(&extract_text(&create_result));
    let task_id = task_json["id"].as_str().unwrap().to_string();

    // 3. Search for the entity
    let search_result = server
        .search_entities(Parameters(tools::SearchEntitiesParams {
            query: "Project Alpha".into(),
            type_name: None,
            category: None,
            limit: None,
        }))
        .await
        .unwrap();
    let search_text = extract_text(&search_result);
    assert!(search_text.contains("Complete Project Alpha"));

    // 4. Create a second entity
    let create2 = server
        .create_entity(Parameters(tools::CreateEntityToolParams {
            type_name: "note".into(),
            title: "Meeting notes for Project Alpha".into(),
            content: Some(serde_json::json!({"body": "Discussed timeline and resources"})),
            metadata: None,
        }))
        .await
        .unwrap();
    let note_json = parse_json(&extract_text(&create2));
    let note_id = note_json["id"].as_str().unwrap().to_string();

    // 5. Create relation between them
    let rel_result = server
        .create_relation(Parameters(tools::CreateRelationToolParams {
            source_entity_id: note_id.clone(),
            target_entity_id: task_id.clone(),
            relation_type: "references".into(),
        }))
        .await
        .unwrap();
    let rel_text = extract_text(&rel_result);
    assert!(rel_text.contains("references"));

    // 6. Get entity with relations
    let get_result = server
        .get_entity(Parameters(tools::GetEntityParams {
            entity_id: task_id.clone(),
        }))
        .await
        .unwrap();
    let get_text = extract_text(&get_result);
    assert!(get_text.contains("Complete Project Alpha"));
    assert!(get_text.contains("relations"));

    // 7. Update entity status
    let update_result = server
        .update_entity(Parameters(tools::UpdateEntityToolParams {
            entity_id: task_id,
            content: Some(serde_json::json!({
                "status": "in_progress",
                "priority": "high",
                "due_date": "2026-12-31"
            })),
            metadata: None,
        }))
        .await
        .unwrap();
    let update_text = extract_text(&update_result);
    assert!(update_text.contains("in_progress"));
}
