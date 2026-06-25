use mcp_entityos::models::entity::CreateEntityParams;
use mcp_entityos::repositories::entity_repository::EntityRepository;
use mcp_entityos::repositories::relation_repository::RelationRepository;
use mcp_entityos::repositories::type_repository::TypeRepository;
use mcp_entityos::services::embedding_service::EmbeddingService;
use mcp_entityos::services::entity_service::EntityService;
use mcp_entityos::services::search_service::SearchService;

mod common;

fn empty_embedding_service() -> EmbeddingService {
    EmbeddingService::new("", "text-embedding-3-small")
}

#[tokio::test]
async fn test_search_text_finds_entity() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let entity_service = EntityService::new(
        EntityRepository::new(pool.clone()),
        TypeRepository::new(pool.clone()),
        RelationRepository::new(pool.clone()),
        empty_embedding_service(),
    );

    entity_service
        .create(CreateEntityParams {
            type_name: "note".into(),
            title: "Rust Performance Guide".into(),
            content_json: Some(serde_json::json!({"body": "Optimization tips for async Rust"})),
            metadata_json: None,
        })
        .await
        .unwrap();

    entity_service
        .create(CreateEntityParams {
            type_name: "note".into(),
            title: "Cooking Basics".into(),
            content_json: Some(serde_json::json!({"body": "How to cook"})),
            metadata_json: None,
        })
        .await
        .unwrap();

    let search_service = SearchService::new(EntityRepository::new(pool), empty_embedding_service());

    let results = search_service.search("rust", None, None, 10).await.unwrap();
    assert!(!results.is_empty());
    assert!(results.iter().any(|e| e.title.contains("Rust")));
}

#[tokio::test]
async fn test_search_empty_returns_empty() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let search_service = SearchService::new(
        EntityRepository::new(pool.clone()),
        empty_embedding_service(),
    );

    let results = search_service
        .search("xyznonexistent123", None, None, 10)
        .await
        .unwrap();
    assert!(results.is_empty());
}

#[tokio::test]
async fn test_search_by_type() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let entity_service = EntityService::new(
        EntityRepository::new(pool.clone()),
        TypeRepository::new(pool.clone()),
        RelationRepository::new(pool.clone()),
        empty_embedding_service(),
    );

    entity_service
        .create(CreateEntityParams {
            type_name: "task".into(),
            title: "Task Alpha".into(),
            content_json: None,
            metadata_json: None,
        })
        .await
        .unwrap();

    entity_service
        .create(CreateEntityParams {
            type_name: "note".into(),
            title: "Note Alpha".into(),
            content_json: None,
            metadata_json: None,
        })
        .await
        .unwrap();

    let search_service = SearchService::new(EntityRepository::new(pool), empty_embedding_service());

    let results = search_service
        .search("alpha", Some("task"), None, 10)
        .await
        .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "Task Alpha");
}

#[tokio::test]
async fn test_list_recent() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let entity_service = EntityService::new(
        EntityRepository::new(pool.clone()),
        TypeRepository::new(pool.clone()),
        RelationRepository::new(pool.clone()),
        empty_embedding_service(),
    );

    for i in 1..=3 {
        entity_service
            .create(CreateEntityParams {
                type_name: "note".into(),
                title: format!("Note {}", i),
                content_json: None,
                metadata_json: None,
            })
            .await
            .unwrap();
    }

    let search_service = SearchService::new(EntityRepository::new(pool), empty_embedding_service());

    let recent = search_service.list_recent(2).await.unwrap();
    assert_eq!(recent.len(), 2);
}
