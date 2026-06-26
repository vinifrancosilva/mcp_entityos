use mcp_entityos::mcp::McpServer;
use mcp_entityos::mcp::tools;
use mcp_entityos::repositories;
use mcp_entityos::services;
use rmcp::handler::server::wrapper::Parameters;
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

fn extract_text(result: &rmcp::model::CallToolResult) -> String {
    result.content[0].as_text().unwrap().text.clone()
}

// ─── list_domains tests ───

#[tokio::test]
async fn test_list_domains_returns_all() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;
    create_domain_entity(&pool, "Finance").await;
    create_domain_entity(&pool, "HR").await;

    let server = build_server(pool).await;

    let result = server.list_domains().await.unwrap();
    let text = extract_text(&result);
    let json: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();

    assert_eq!(json.len(), 3, "Should return all 3 domains");

    let titles: Vec<&str> = json.iter().map(|d| d["title"].as_str().unwrap()).collect();
    // Should be sorted by title
    assert_eq!(titles, vec!["CRM", "Finance", "HR"]);

    for domain in &json {
        assert!(domain["id"].is_string(), "Each domain must have an id");
        assert!(domain["title"].is_string(), "Each domain must have a title");
    }
}

#[tokio::test]
async fn test_list_domains_empty() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let server = build_server(pool).await;

    let result = server.list_domains().await.unwrap();
    let text = extract_text(&result);
    let json: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();

    assert!(
        json.is_empty(),
        "Should return empty array when no domains exist"
    );
}

// ─── switch_domain tests ───

#[tokio::test]
async fn test_switch_from_domain_to_graph() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;

    let server = build_server(pool).await;

    // First switch to CRM
    let result = server
        .switch_domain(Parameters(tools::SwitchDomainParams {
            domain: "CRM".to_string(),
        }))
        .await
        .unwrap();
    let text = extract_text(&result);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["scope"], "domain");
    assert_eq!(json["current_domain"], "CRM");

    // Then switch to graph
    let result = server
        .switch_domain(Parameters(tools::SwitchDomainParams {
            domain: "graph".to_string(),
        }))
        .await
        .unwrap();
    let text = extract_text(&result);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["scope"], "graph");

    let current = server.current_domain.read().unwrap();
    assert!(current.is_none(), "Domain should be cleared in graph scope");
}

#[tokio::test]
async fn test_switch_from_graph_to_domain() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;

    let server = build_server(pool).await;

    // Start in graph scope (default)
    {
        let current = server.current_domain.read().unwrap();
        assert!(current.is_none());
    }

    // Switch to CRM
    let result = server
        .switch_domain(Parameters(tools::SwitchDomainParams {
            domain: "CRM".to_string(),
        }))
        .await
        .unwrap();
    let text = extract_text(&result);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["scope"], "domain");
    assert_eq!(json["current_domain"], "CRM");

    let current = server.current_domain.read().unwrap();
    assert!(current.is_some());
    assert_eq!(current.as_ref().unwrap().title, "CRM");
}

#[tokio::test]
async fn test_switch_between_domains() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;
    create_domain_entity(&pool, "Projects").await;

    let server = build_server(pool).await;

    // Switch to CRM
    let result = server
        .switch_domain(Parameters(tools::SwitchDomainParams {
            domain: "CRM".to_string(),
        }))
        .await
        .unwrap();
    let text = extract_text(&result);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["scope"], "domain");
    assert_eq!(json["current_domain"], "CRM");

    // Switch directly from CRM to Projects
    let result = server
        .switch_domain(Parameters(tools::SwitchDomainParams {
            domain: "Projects".to_string(),
        }))
        .await
        .unwrap();
    let text = extract_text(&result);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["scope"], "domain");
    assert_eq!(json["current_domain"], "Projects");

    let current = server.current_domain.read().unwrap();
    assert!(current.is_some());
    assert_eq!(current.as_ref().unwrap().title, "Projects");
}

#[tokio::test]
async fn test_switch_to_nonexistent_domain() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let server = build_server(pool).await;

    let result = server
        .switch_domain(Parameters(tools::SwitchDomainParams {
            domain: "NonExistent".to_string(),
        }))
        .await;

    assert!(result.is_err(), "Should error on nonexistent domain");
}

// ─── get_domain_context tests ───

#[tokio::test]
async fn test_context_initial_state() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;
    create_domain_entity(&pool, "Projects").await;

    let server = build_server(pool).await;

    let result = server.get_domain_context().await.unwrap();
    let text = extract_text(&result);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();

    assert_eq!(json["scope"], "graph");
    assert!(json["current_domain"].is_null());
    assert!(
        json["available_domains"].is_array(),
        "available_domains must be an array"
    );

    let domains = json["available_domains"].as_array().unwrap();
    assert_eq!(domains.len(), 2);

    let titles: Vec<&str> = domains
        .iter()
        .map(|d| d["title"].as_str().unwrap())
        .collect();
    assert!(titles.contains(&"CRM"));
    assert!(titles.contains(&"Projects"));
}

#[tokio::test]
async fn test_context_after_select() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    create_domain_entity(&pool, "CRM").await;
    create_domain_entity(&pool, "Projects").await;

    let server = build_server(pool).await;

    // Switch to CRM first
    server
        .switch_domain(Parameters(tools::SwitchDomainParams {
            domain: "CRM".to_string(),
        }))
        .await
        .unwrap();

    // Now check context
    let result = server.get_domain_context().await.unwrap();
    let text = extract_text(&result);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();

    assert_eq!(json["scope"], "domain");
    assert_eq!(json["current_domain"], "CRM");

    let domains = json["available_domains"].as_array().unwrap();
    assert_eq!(domains.len(), 2);

    // Switch to graph and check again
    server
        .switch_domain(Parameters(tools::SwitchDomainParams {
            domain: "graph".to_string(),
        }))
        .await
        .unwrap();

    let result = server.get_domain_context().await.unwrap();
    let text = extract_text(&result);
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();

    assert_eq!(json["scope"], "graph");
    assert!(json["current_domain"].is_null());

    let domains = json["available_domains"].as_array().unwrap();
    assert_eq!(domains.len(), 2);
}
