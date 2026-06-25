use mcp_entityos::models::entity::RelatedEntity;
use mcp_entityos::models::entity_relation::{CreateRelationParams, RelationType};
use mcp_entityos::repositories::entity_repository::EntityRepository;
use mcp_entityos::repositories::relation_repository::RelationRepository;
use mcp_entityos::services::relation_service::RelationService;

mod common;

async fn create_test_entity(pool: &sqlx::PgPool, title: &str, type_name: &str) -> uuid::Uuid {
    let type_id = common::get_seeded_type_id(pool, type_name).await;
    let repo = EntityRepository::new(pool.clone());
    let entity = repo
        .create(
            type_id,
            title,
            &serde_json::json!({}),
            &serde_json::json!({}),
        )
        .await
        .unwrap();
    entity.id
}

#[tokio::test]
async fn test_direct_outgoing_relations() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let a = create_test_entity(&pool, "Entity A", "task").await;
    let b = create_test_entity(&pool, "Entity B", "task").await;
    let c = create_test_entity(&pool, "Entity C", "task").await;

    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    service
        .create(CreateRelationParams {
            source_entity_id: a,
            target_entity_id: b,
            relation_type: RelationType::DependsOn,
        })
        .await
        .unwrap();

    service
        .create(CreateRelationParams {
            source_entity_id: a,
            target_entity_id: c,
            relation_type: RelationType::DependsOn,
        })
        .await
        .unwrap();

    let related: Vec<RelatedEntity> = service
        .get_related_entities(a, None, "outgoing", 1, 10)
        .await
        .unwrap();

    assert_eq!(related.len(), 2, "Expected 2 outgoing relations from A");
    let titles: Vec<&str> = related.iter().map(|r| r.title.as_str()).collect();
    assert!(titles.contains(&"Entity B"));
    assert!(titles.contains(&"Entity C"));
    assert!(related.iter().all(|r| r.depth == 1));
    assert!(related.iter().all(|r| r.direction == "outgoing"));
}

#[tokio::test]
async fn test_direct_incoming_relations() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let a = create_test_entity(&pool, "Entity A", "task").await;
    let b = create_test_entity(&pool, "Entity B", "task").await;
    let c = create_test_entity(&pool, "Entity C", "task").await;

    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    service
        .create(CreateRelationParams {
            source_entity_id: a,
            target_entity_id: b,
            relation_type: RelationType::Uses,
        })
        .await
        .unwrap();

    service
        .create(CreateRelationParams {
            source_entity_id: c,
            target_entity_id: b,
            relation_type: RelationType::Uses,
        })
        .await
        .unwrap();

    let related: Vec<RelatedEntity> = service
        .get_related_entities(b, None, "incoming", 1, 10)
        .await
        .unwrap();

    assert_eq!(related.len(), 2, "Expected 2 incoming relations to B");
    let titles: Vec<&str> = related.iter().map(|r| r.title.as_str()).collect();
    assert!(titles.contains(&"Entity A"));
    assert!(titles.contains(&"Entity C"));
    assert!(related.iter().all(|r| r.depth == 1));
    assert!(related.iter().all(|r| r.direction == "incoming"));
}

#[tokio::test]
async fn test_depth_2_traversal() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let a = create_test_entity(&pool, "Entity A", "note").await;
    let b = create_test_entity(&pool, "Entity B", "note").await;
    let c = create_test_entity(&pool, "Entity C", "note").await;

    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    service
        .create(CreateRelationParams {
            source_entity_id: a,
            target_entity_id: b,
            relation_type: RelationType::DependsOn,
        })
        .await
        .unwrap();

    service
        .create(CreateRelationParams {
            source_entity_id: b,
            target_entity_id: c,
            relation_type: RelationType::DependsOn,
        })
        .await
        .unwrap();

    let related: Vec<RelatedEntity> = service
        .get_related_entities(a, None, "outgoing", 2, 10)
        .await
        .unwrap();

    assert_eq!(related.len(), 2, "Expected B and C with depth=2 from A");
    let titles: Vec<&str> = related.iter().map(|r| r.title.as_str()).collect();
    assert!(
        titles.contains(&"Entity B"),
        "Should contain direct relation B at depth 1"
    );
    assert!(
        titles.contains(&"Entity C"),
        "Should contain transitive relation C at depth 2"
    );
}

#[tokio::test]
async fn test_relation_type_filter() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let a = create_test_entity(&pool, "Entity A", "note").await;
    let b = create_test_entity(&pool, "Entity B", "note").await;
    let c = create_test_entity(&pool, "Entity C", "note").await;

    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    service
        .create(CreateRelationParams {
            source_entity_id: a,
            target_entity_id: b,
            relation_type: RelationType::DependsOn,
        })
        .await
        .unwrap();

    service
        .create(CreateRelationParams {
            source_entity_id: a,
            target_entity_id: c,
            relation_type: RelationType::References,
        })
        .await
        .unwrap();

    let related: Vec<RelatedEntity> = service
        .get_related_entities(a, Some(RelationType::DependsOn), "outgoing", 1, 10)
        .await
        .unwrap();

    assert_eq!(
        related.len(),
        1,
        "Expected only 1 result when filtering by DependsOn"
    );
    assert_eq!(related[0].title, "Entity B");
    assert_eq!(related[0].relation_type, RelationType::DependsOn);
}

#[tokio::test]
async fn test_no_relations() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let a = create_test_entity(&pool, "Isolated Entity", "task").await;

    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    let related: Vec<RelatedEntity> = service
        .get_related_entities(a, None, "outgoing", 1, 10)
        .await
        .unwrap();

    assert!(
        related.is_empty(),
        "Expected no relations for isolated entity"
    );
}

#[tokio::test]
async fn test_direction_both() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;

    let a = create_test_entity(&pool, "Entity A", "task").await;
    let b = create_test_entity(&pool, "Entity B", "task").await;
    let c = create_test_entity(&pool, "Entity C", "task").await;

    let service = RelationService::new(
        RelationRepository::new(pool.clone()),
        EntityRepository::new(pool),
    );

    service
        .create(CreateRelationParams {
            source_entity_id: a,
            target_entity_id: b,
            relation_type: RelationType::DependsOn,
        })
        .await
        .unwrap();

    service
        .create(CreateRelationParams {
            source_entity_id: c,
            target_entity_id: a,
            relation_type: RelationType::Supports,
        })
        .await
        .unwrap();

    let related: Vec<RelatedEntity> = service
        .get_related_entities(a, None, "both", 1, 10)
        .await
        .unwrap();

    assert_eq!(
        related.len(),
        2,
        "Expected 2 results with direction=both from A"
    );
    let titles: Vec<&str> = related.iter().map(|r| r.title.as_str()).collect();
    assert!(
        titles.contains(&"Entity B"),
        "Should contain outgoing relation B"
    );
    assert!(
        titles.contains(&"Entity C"),
        "Should contain incoming relation C"
    );
}
