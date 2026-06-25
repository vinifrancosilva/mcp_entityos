use mcp_entityos::session::{Scope, SessionManager};
use uuid::Uuid;

mod common;

async fn create_domain_entity(pool: &sqlx::PgPool, title: &str) -> Uuid {
    let type_id: (Uuid,) = sqlx::query_as("SELECT id FROM entity_types WHERE name = 'Domain'")
        .fetch_one(pool)
        .await
        .expect("Domain type not found");

    let entity: (Uuid,) = sqlx::query_as(
        "INSERT INTO entities (type_id, title, content_json, metadata_json) VALUES ($1, $2, '{}', '{}') RETURNING id",
    )
    .bind(type_id.0)
    .bind(title)
    .fetch_one(pool)
    .await
    .expect("Failed to create Domain entity");

    entity.0
}

#[tokio::test]
async fn test_init_session_no_domains_returns_graph_scope() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let manager = SessionManager::new(pool);

    let info = manager.init_session().await.unwrap();

    assert_eq!(info.scope, Scope::Graph);
    assert!(info.available_domains.is_empty());
    assert!(info.current_domain.is_none());
    assert!(info.reason.is_some());
    assert!(info.message.is_some());
    assert!(!info.session_id.is_empty());
}

#[tokio::test]
async fn test_init_session_with_domains_returns_domain_scope() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;
    create_domain_entity(&pool, "Projects").await;

    let manager = SessionManager::new(pool);

    let info = manager.init_session().await.unwrap();

    assert_eq!(info.scope, Scope::Domain);
    assert_eq!(info.available_domains.len(), 2);
    assert!(info.current_domain.is_none());
    assert!(info.reason.is_none());
    assert!(!info.session_id.is_empty());

    let names: Vec<&str> = info
        .available_domains
        .iter()
        .map(|d| d.name.as_str())
        .collect();
    assert!(names.contains(&"CRM"));
    assert!(names.contains(&"Projects"));
}

#[tokio::test]
async fn test_select_domain_changes_scope() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;

    let manager = SessionManager::new(pool);

    let info = manager.init_session().await.unwrap();
    let session_id = info.session_id.clone();
    assert_eq!(info.scope, Scope::Domain);

    let updated = manager.select_domain(&session_id, "CRM").await.unwrap();

    assert_eq!(updated.scope, Scope::Domain);
    assert_eq!(updated.current_domain.as_deref(), Some("CRM"));
    assert!(!updated.available_domains.is_empty());
}

#[tokio::test]
async fn test_set_graph_scope_from_domain() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;

    let manager = SessionManager::new(pool);

    let info = manager.init_session().await.unwrap();
    let session_id = info.session_id.clone();

    let selected = manager.select_domain(&session_id, "CRM").await.unwrap();
    assert_eq!(selected.scope, Scope::Domain);
    assert_eq!(selected.current_domain.as_deref(), Some("CRM"));

    let graph = manager.set_graph_scope(&session_id).await.unwrap();

    assert_eq!(graph.scope, Scope::Graph);
    assert!(graph.current_domain.is_none());
}

#[tokio::test]
async fn test_select_nonexistent_domain_errors() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let manager = SessionManager::new(pool);

    let info = manager.init_session().await.unwrap();
    let session_id = info.session_id.clone();

    let result = manager.select_domain(&session_id, "NonExistent").await;
    assert!(result.is_err());

    let err = result.unwrap_err().to_string();
    assert!(err.contains("NonExistent"));
}

#[tokio::test]
async fn test_get_session_info_returns_cached_state() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;

    let manager = SessionManager::new(pool);

    let info = manager.init_session().await.unwrap();
    let session_id = info.session_id.clone();

    let selected = manager.select_domain(&session_id, "CRM").await.unwrap();
    assert_eq!(selected.current_domain.as_deref(), Some("CRM"));

    let cached = manager.get_session_info(&session_id).await.unwrap();
    assert_eq!(cached.scope, Scope::Domain);
    assert_eq!(cached.current_domain.as_deref(), Some("CRM"));
}

#[tokio::test]
async fn test_get_session_info_missing_returns_none() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let manager = SessionManager::new(pool);

    let result = manager.get_session_info("nonexistent-session-id").await;
    assert!(result.is_none());
}

#[tokio::test]
async fn test_serial_clean_includes_domain_type() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let row: Option<(uuid::Uuid, String)> =
        sqlx::query_as("SELECT id, category FROM entity_types WHERE name = 'Domain'")
            .fetch_optional(&pool)
            .await
            .unwrap();

    assert!(row.is_some());
    let (_, category) = row.unwrap();
    assert_eq!(category, "operational");
}
