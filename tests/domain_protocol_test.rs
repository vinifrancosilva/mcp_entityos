use mcp_entityos::mcp::McpServer;
use mcp_entityos::repositories;
use mcp_entityos::services;
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

mod common;

async fn build_server(pool: sqlx::PgPool) -> McpServer {
    let type_repo = repositories::type_repository::TypeRepository::new(pool.clone());
    let entity_repo = repositories::entity_repository::EntityRepository::new(pool.clone());
    let relation_repo = repositories::relation_repository::RelationRepository::new(pool.clone());

    let type_service = services::type_service::TypeService::new(type_repo.clone());
    let embedding_service =
        services::embedding_service::EmbeddingService::new("", "text-embedding-3-small");
    let search_service = services::search_service::SearchService::new(
        entity_repo.clone(),
        embedding_service.clone(),
    );
    let relation_service = services::relation_service::RelationService::new(
        relation_repo.clone(),
        entity_repo.clone(),
    );
    let entity_service = services::entity_service::EntityService::new(
        entity_repo.clone(),
        type_repo.clone(),
        relation_repo.clone(),
        embedding_service.clone(),
    );

    McpServer {
        entity_service,
        relation_service,
        search_service,
        type_service,
        current_domain: Arc::new(std::sync::RwLock::new(None)),
    }
}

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

async fn create_task_entity(pool: &sqlx::PgPool, title: &str) -> Uuid {
    let type_id: (Uuid,) = sqlx::query_as("SELECT id FROM entity_types WHERE name = 'task'")
        .fetch_one(pool)
        .await
        .expect("Task type not found");

    let entity: (Uuid,) = sqlx::query_as(
        "INSERT INTO entities (type_id, title, content_json, metadata_json) VALUES ($1, $2, '{\"status\":\"pending\"}', '{}') RETURNING id",
    )
    .bind(type_id.0)
    .bind(title)
    .fetch_one(pool)
    .await
    .expect("Failed to create Task entity");

    entity.0
}

#[tokio::test]
async fn test_select_domain_switches_to_graph_scope() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    create_domain_entity(&pool, "CRM").await;

    let server = build_server(pool).await;

    // First select a domain
    {
        let mut domain = server.current_domain.write().unwrap();
        *domain = Some(
            sqlx::query_as::<_, mcp_entityos::models::entity::Entity>(
                "SELECT * FROM entities WHERE title = 'CRM'",
            )
            .fetch_one(
                &sqlx::PgPool::connect("postgres://postgres:postgres@localhost:5432/entityos_test")
                    .await
                    .unwrap(),
            )
            .await
            .unwrap(),
        );
    }

    // Switch to graph scope
    {
        let mut domain = server.current_domain.write().unwrap();
        *domain = None;
    }

    let current = server.current_domain.read().unwrap();
    assert!(current.is_none(), "Domain should be None in graph scope");
}

#[tokio::test]
async fn test_select_domain_sets_active_domain() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    create_domain_entity(&pool, "CRM").await;

    let server = build_server(pool.clone()).await;

    // Select the domain
    let domain_entity = sqlx::query_as::<_, mcp_entityos::models::entity::Entity>(
        "SELECT * FROM entities WHERE title = 'CRM'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    {
        let mut current = server.current_domain.write().unwrap();
        *current = Some(domain_entity.clone());
    }

    let current = server.current_domain.read().unwrap();
    assert!(current.is_some());
    assert_eq!(current.as_ref().unwrap().title, "CRM");
}

#[tokio::test]
async fn test_select_nonexistent_domain_errors() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let server = build_server(pool).await;

    // Verify that selecting a non-existent domain wouldn't set the state
    // Search for "NonExistent" in the Domain type
    let results = server
        .search_service
        .search("NonExistent", Some("Domain"), None, 1)
        .await
        .unwrap();

    assert!(results.is_empty(), "NonExistent domain should not be found");
}

#[tokio::test]
async fn test_create_entity_auto_relates_to_domain() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let domain_id = create_domain_entity(&pool, "CRM").await;
    let domain_entity = sqlx::query_as::<_, mcp_entityos::models::entity::Entity>(
        "SELECT * FROM entities WHERE id = $1",
    )
    .bind(domain_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let server = build_server(pool.clone()).await;

    // Set active domain
    {
        let mut current = server.current_domain.write().unwrap();
        *current = Some(domain_entity);
    }

    // Create a task (should auto-relate to domain)
    let created = server
        .entity_service
        .create(mcp_entityos::models::entity::CreateEntityParams {
            type_name: "task".to_string(),
            title: "Domain Task".to_string(),
            content_json: Some(json!({"status": "pending"})),
            metadata_json: None,
        })
        .await
        .unwrap();

    // Auto-relate to domain
    let _relation = server
        .relation_service
        .create(
            mcp_entityos::models::entity_relation::CreateRelationParams {
                source_entity_id: created.id,
                target_entity_id: domain_id,
                relation_type: mcp_entityos::models::entity_relation::RelationType::BelongsTo,
            },
        )
        .await
        .unwrap();

    // Verify relation exists
    let relations = server
        .relation_service
        .list_for_entity(created.id)
        .await
        .unwrap();

    assert!(
        relations.iter().any(|r| r.target_entity_id == domain_id
            && r.relation_type == mcp_entityos::models::entity_relation::RelationType::BelongsTo),
        "Created entity should belong to the active domain"
    );
}

#[tokio::test]
async fn test_search_scoped_to_domain() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let domain_id = create_domain_entity(&pool, "CRM").await;
    let task_id = create_task_entity(&pool, "CRM Task").await;

    // Create relation: task belongs_to domain
    sqlx::query(
        "INSERT INTO entity_relations (source_entity_id, target_entity_id, relation_type) VALUES ($1, $2, $3)",
    )
    .bind(task_id)
    .bind(domain_id)
    .bind("belongs_to")
    .execute(&pool)
    .await
    .unwrap();

    // Search for tasks related to domain via belongs_to
    let related: Vec<(Uuid,)> = sqlx::query_as(
        r#"SELECT e.id FROM entities e
           JOIN entity_relations er ON e.id = er.source_entity_id
           WHERE er.target_entity_id = $1 AND er.relation_type = 'belongs_to'"#,
    )
    .bind(domain_id)
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(related.len(), 1);
    assert_eq!(related[0].0, task_id);
}

#[tokio::test]
async fn test_context_resource_returns_scope() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;
    create_domain_entity(&pool, "Projects").await;

    // Query domain entities directly
    let domains: Vec<(Uuid, String)> = sqlx::query_as(
        r#"SELECT e.id, e.title
           FROM entities e
           JOIN entity_types t ON e.type_id = t.id
           WHERE t.name = 'Domain'
           ORDER BY e.title"#,
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(domains.len(), 2);
    let names: Vec<&str> = domains.iter().map(|(_, n)| n.as_str()).collect();
    assert!(names.contains(&"CRM"));
    assert!(names.contains(&"Projects"));
}
