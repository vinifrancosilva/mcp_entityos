use chrono::Utc;
use mcp_entityos::mcp::McpServer;
use mcp_entityos::models::entity::Entity;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

fn dummy_server() -> McpServer {
    let bogus_pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://localhost/unused")
        .unwrap();

    let type_repo =
        mcp_entityos::repositories::type_repository::TypeRepository::new(bogus_pool.clone());
    let entity_repo =
        mcp_entityos::repositories::entity_repository::EntityRepository::new(bogus_pool.clone());
    let relation_repo = mcp_entityos::repositories::relation_repository::RelationRepository::new(
        bogus_pool.clone(),
    );
    let embedding_service = mcp_entityos::services::embedding_service::EmbeddingService::new(
        "",
        "text-embedding-3-small",
    );

    McpServer {
        entity_service: mcp_entityos::services::entity_service::EntityService::new(
            entity_repo.clone(),
            type_repo.clone(),
            relation_repo.clone(),
            embedding_service.clone(),
        ),
        relation_service: mcp_entityos::services::relation_service::RelationService::new(
            relation_repo.clone(),
            entity_repo.clone(),
        ),
        search_service: mcp_entityos::services::search_service::SearchService::new(
            entity_repo.clone(),
            embedding_service,
        ),
        type_service: mcp_entityos::services::type_service::TypeService::new(type_repo),
        current_domain: Arc::new(RwLock::new(None)),
    }
}

fn dummy_domain(title: &str) -> Entity {
    Entity {
        id: Uuid::new_v4(),
        type_id: Uuid::new_v4(),
        title: title.to_string(),
        content_json: serde_json::json!({}),
        metadata_json: serde_json::json!({}),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

#[tokio::test]
async fn cloned_servers_do_not_share_current_domain_state() {
    let server_a = dummy_server();
    let server_b = server_a.clone();

    {
        let mut domain = server_a.current_domain.write().unwrap();
        *domain = Some(dummy_domain("CRM"));
    }

    let a_domain = server_a.current_domain.read().unwrap();
    let b_domain = server_b.current_domain.read().unwrap();

    assert_eq!(a_domain.as_ref().map(|e| e.title.as_str()), Some("CRM"));
    assert!(
        b_domain.is_none(),
        "cloned MCP sessions must not share domain state"
    );
    assert!(!Arc::ptr_eq(
        &server_a.current_domain,
        &server_b.current_domain
    ));
}
