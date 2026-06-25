use mcp_entityos::models::entity_relation::{CreateRelationParams, RelationType};
use mcp_entityos::repositories::entity_repository::EntityRepository;
use mcp_entityos::repositories::relation_repository::RelationRepository;
use mcp_entityos::services::relation_service::RelationService;

mod common;

async fn setup_entities(pool: &sqlx::PgPool) -> (uuid::Uuid, uuid::Uuid) {
    let type_id = common::get_seeded_type_id(pool, "task").await;
    let repo = EntityRepository::new(pool.clone());

    let e1 = repo
        .create(
            type_id,
            "Source",
            &serde_json::json!({}),
            &serde_json::json!({}),
        )
        .await
        .unwrap();

    let e2 = repo
        .create(
            type_id,
            "Target",
            &serde_json::json!({}),
            &serde_json::json!({}),
        )
        .await
        .unwrap();

    (e1.id, e2.id)
}

#[tokio::test]
async fn test_create_valid() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let (source_id, target_id) = setup_entities(&pool).await;
    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    let relation = service
        .create(CreateRelationParams {
            source_entity_id: source_id,
            target_entity_id: target_id,
            relation_type: RelationType::BelongsTo,
        })
        .await
        .unwrap();

    assert_eq!(relation.relation_type, RelationType::BelongsTo);
}

#[tokio::test]
async fn test_create_self_relation() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let (source_id, _) = setup_entities(&pool).await;
    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    let result = service
        .create(CreateRelationParams {
            source_entity_id: source_id,
            target_entity_id: source_id,
            relation_type: RelationType::Uses,
        })
        .await;

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("itself"));
}

#[tokio::test]
async fn test_create_source_not_found() {
    let pool = common::test_pool().await;
    let (_, target_id) = setup_entities(&pool).await;
    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    let result = service
        .create(CreateRelationParams {
            source_entity_id: uuid::Uuid::new_v4(),
            target_entity_id: target_id,
            relation_type: RelationType::Uses,
        })
        .await;

    assert!(result.is_err());
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("Source entity not found")
    );
}

#[tokio::test]
async fn test_create_target_not_found() {
    let pool = common::test_pool().await;
    let (source_id, _) = setup_entities(&pool).await;
    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    let result = service
        .create(CreateRelationParams {
            source_entity_id: source_id,
            target_entity_id: uuid::Uuid::new_v4(),
            relation_type: RelationType::Uses,
        })
        .await;

    assert!(result.is_err());
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("Target entity not found")
    );
}

#[tokio::test]
async fn test_delete_relation() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let (source_id, target_id) = setup_entities(&pool).await;
    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    let relation = service
        .create(CreateRelationParams {
            source_entity_id: source_id,
            target_entity_id: target_id,
            relation_type: RelationType::References,
        })
        .await
        .unwrap();

    let deleted = service.delete(relation.id).await.unwrap();
    assert!(deleted);
}
