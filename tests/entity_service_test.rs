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
async fn test_create_entity() {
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
            type_name: "task".into(),
            title: "My Task".into(),
            content_json: Some(serde_json::json!({"status": "pending"})),
            metadata_json: Some(serde_json::json!({"importance": 8})),
        })
        .await
        .unwrap();

    assert_eq!(entity.title, "My Task");
    assert_eq!(entity.content_json, serde_json::json!({"status": "pending"}));
}

#[tokio::test]
async fn test_create_entity_invalid_type() {
    let pool = common::test_pool().await;
    let service = EntityService::new(
        EntityRepository::new(pool.clone()),
        TypeRepository::new(pool.clone()),
        RelationRepository::new(pool.clone()),
        empty_embedding_service(),
    );

    let result = service
        .create(CreateEntityParams {
            type_name: "nonexistent_type".into(),
            title: "Fail".into(),
            content_json: None,
            metadata_json: None,
        })
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_get_by_id_with_relations() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let type_repo = TypeRepository::new(pool.clone());
    let entity_repo = EntityRepository::new(pool.clone());
    let relation_repo = RelationRepository::new(pool.clone());
    let service = EntityService::new(
        entity_repo.clone(),
        type_repo.clone(),
        relation_repo.clone(),
        empty_embedding_service(),
    );

    let task_type = common::get_seeded_type_id(&pool, "task").await;
    let e1 = entity_repo
        .create(task_type, "Entity 1", &serde_json::json!({}), &serde_json::json!({}))
        .await
        .unwrap();
    let e2 = entity_repo
        .create(task_type, "Entity 2", &serde_json::json!({}), &serde_json::json!({}))
        .await
        .unwrap();
    relation_repo
        .create(&mcp_entityos::models::entity_relation::CreateRelationParams {
            source_entity_id: e1.id,
            target_entity_id: e2.id,
            relation_type: mcp_entityos::models::entity_relation::RelationType::DependsOn,
        })
        .await
        .unwrap();

    let result = service.get_by_id(e1.id).await.unwrap().unwrap();
    assert_eq!(result.relations.len(), 1);
    assert_eq!(result.relations[0].relation_type, mcp_entityos::models::entity_relation::RelationType::DependsOn);
    assert!(result.entity_type.is_some());
}

#[tokio::test]
async fn test_update_entity() {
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
            title: "Original Title".into(),
            content_json: Some(serde_json::json!({"v": 1})),
            metadata_json: None,
        })
        .await
        .unwrap();

    let updated = service
        .update(entity.id, Some(serde_json::json!({"v": 2})), None)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(updated.content_json, serde_json::json!({"v": 2}));
    assert_eq!(updated.title, "Original Title");
}

#[tokio::test]
async fn test_update_entity_not_found() {
    let pool = common::test_pool().await;
    let service = EntityService::new(
        EntityRepository::new(pool.clone()),
        TypeRepository::new(pool.clone()),
        RelationRepository::new(pool.clone()),
        empty_embedding_service(),
    );

    let result = service
        .update(uuid::Uuid::new_v4(), Some(serde_json::json!({})), None)
        .await
        .unwrap();

    assert!(result.is_none());
}
