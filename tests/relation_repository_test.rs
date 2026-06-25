use mcp_entityos::models::entity_relation::{CreateRelationParams, RelationType};
use mcp_entityos::repositories::entity_repository::EntityRepository;
use mcp_entityos::repositories::relation_repository::RelationRepository;

mod common;

async fn setup(pool: &sqlx::PgPool) -> (uuid::Uuid, uuid::Uuid) {
    common::serial_clean_db(pool).await;
    let type_id = common::get_seeded_type_id(pool, "task").await;
    let entity_repo = EntityRepository::new(pool.clone());

    let e1 = entity_repo
        .create(
            type_id,
            "Source Entity",
            &serde_json::json!({}),
            &serde_json::json!({}),
        )
        .await
        .unwrap();

    let e2 = entity_repo
        .create(
            type_id,
            "Target Entity",
            &serde_json::json!({}),
            &serde_json::json!({}),
        )
        .await
        .unwrap();

    (e1.id, e2.id)
}

#[tokio::test]
async fn test_create_relation() {
    let pool = common::test_pool().await;
    let (source_id, target_id) = setup(&pool).await;
    let repo = RelationRepository::new(pool);

    let relation = repo
        .create(&CreateRelationParams {
            source_entity_id: source_id,
            target_entity_id: target_id,
            relation_type: RelationType::DependsOn,
        })
        .await
        .unwrap();

    assert_eq!(relation.source_entity_id, source_id);
    assert_eq!(relation.target_entity_id, target_id);
    assert_eq!(relation.relation_type, RelationType::DependsOn);
    assert!(!relation.id.is_nil());
}

#[tokio::test]
async fn test_create_duplicate_relation_fails() {
    let pool = common::test_pool().await;
    let (source_id, target_id) = setup(&pool).await;
    let repo = RelationRepository::new(pool);

    let params = CreateRelationParams {
        source_entity_id: source_id,
        target_entity_id: target_id,
        relation_type: RelationType::References,
    };

    let first = repo.create(&params).await;
    assert!(first.is_ok());

    let second = repo.create(&params).await;
    assert!(second.is_err());
}

#[tokio::test]
async fn test_delete_relation() {
    let pool = common::test_pool().await;
    let (source_id, target_id) = setup(&pool).await;
    let repo = RelationRepository::new(pool);

    let relation = repo
        .create(&CreateRelationParams {
            source_entity_id: source_id,
            target_entity_id: target_id,
            relation_type: RelationType::Blocks,
        })
        .await
        .unwrap();

    let deleted = repo.delete(relation.id).await.unwrap();
    assert!(deleted);

    let found = repo.get_by_id(relation.id).await.unwrap();
    assert!(found.is_none());
}

#[tokio::test]
async fn test_delete_nonexistent_returns_false() {
    let pool = common::test_pool().await;
    let repo = RelationRepository::new(pool);

    let deleted = repo.delete(uuid::Uuid::new_v4()).await.unwrap();
    assert!(!deleted);
}

#[tokio::test]
async fn test_get_by_id() {
    let pool = common::test_pool().await;
    let (source_id, target_id) = setup(&pool).await;
    let repo = RelationRepository::new(pool);

    let relation = repo
        .create(&CreateRelationParams {
            source_entity_id: source_id,
            target_entity_id: target_id,
            relation_type: RelationType::Supports,
        })
        .await
        .unwrap();

    let found = repo.get_by_id(relation.id).await.unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap().relation_type, RelationType::Supports);
}

#[tokio::test]
async fn test_list_for_entity() {
    let pool = common::test_pool().await;
    let (source_id, target_id) = setup(&pool).await;
    let repo = RelationRepository::new(pool);

    repo.create(&CreateRelationParams {
        source_entity_id: source_id,
        target_entity_id: target_id,
        relation_type: RelationType::RelatedTo,
    })
    .await
    .unwrap();

    repo.create(&CreateRelationParams {
        source_entity_id: target_id,
        target_entity_id: source_id,
        relation_type: RelationType::Uses,
    })
    .await
    .unwrap();

    let relations = repo.list_for_entity(source_id).await.unwrap();
    assert_eq!(relations.len(), 2);
    assert!(
        relations
            .iter()
            .any(|r| r.relation_type == RelationType::RelatedTo)
    );
    assert!(
        relations
            .iter()
            .any(|r| r.relation_type == RelationType::Uses)
    );
}
