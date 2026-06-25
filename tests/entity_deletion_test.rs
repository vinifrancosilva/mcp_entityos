use mcp_entityos::models::entity::CreateEntityParams;
use mcp_entityos::repositories::entity_repository::EntityRepository;
use mcp_entityos::repositories::relation_repository::RelationRepository;
use mcp_entityos::repositories::type_repository::TypeRepository;
use mcp_entityos::services::embedding_service::EmbeddingService;
use mcp_entityos::services::entity_service::EntityService;

mod common;

fn empty_embedding_service() -> EmbeddingService {
    EmbeddingService::new("", "text-embedding-3-small")
}

#[tokio::test]
async fn test_delete_existing_entity() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let service = EntityService::new(
        EntityRepository::new(pool.clone()),
        TypeRepository::new(pool.clone()),
        RelationRepository::new(pool.clone()),
        empty_embedding_service(),
    );

    let entity = service
        .create(CreateEntityParams {
            type_name: "note".into(),
            title: "To Be Deleted".into(),
            content_json: Some(serde_json::json!({"body": "ephemeral"})),
            metadata_json: None,
        })
        .await
        .unwrap();

    let deleted = service.delete(entity.id).await.unwrap();
    assert!(deleted, "Expected entity to be deleted successfully");

    let found = service.get_by_id(entity.id).await.unwrap();
    assert!(found.is_none(), "Entity should not exist after deletion");
}

#[tokio::test]
async fn test_delete_nonexistent_entity() {
    let pool = common::test_pool().await;
    let service = EntityService::new(
        EntityRepository::new(pool.clone()),
        TypeRepository::new(pool.clone()),
        RelationRepository::new(pool.clone()),
        empty_embedding_service(),
    );

    let deleted = service.delete(uuid::Uuid::new_v4()).await.unwrap();
    assert!(!deleted, "Deleting nonexistent entity should return false");
}
