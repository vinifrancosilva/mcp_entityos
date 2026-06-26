use mcp_entityos::repositories::entity_repository::EntityRepository;
use pgvector::Vector;

mod common;

async fn create_test_entity(
    pool: &sqlx::PgPool,
    title: &str,
    content: &serde_json::Value,
) -> uuid::Uuid {
    let type_id = common::get_seeded_type_id(pool, "note").await;
    let repo = EntityRepository::new(pool.clone());
    let entity = repo
        .create(type_id, title, content, &serde_json::json!({}))
        .await
        .unwrap();
    entity.id
}

#[tokio::test]
async fn test_create_and_get_entity() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    let type_id = common::get_seeded_type_id(&pool, "task").await;
    let content = serde_json::json!({"status": "pending", "priority": "high"});

    let entity = repo
        .create(
            type_id,
            "Test Task",
            &content,
            &serde_json::json!({"tags": ["test"]}),
        )
        .await
        .unwrap();

    assert_eq!(entity.title, "Test Task");
    assert_eq!(entity.content_json, content);
    assert!(!entity.id.is_nil());

    let fetched = repo.get_by_id(entity.id).await.unwrap().unwrap();
    assert_eq!(fetched.title, "Test Task");
}

#[tokio::test]
async fn test_get_by_id_not_found() {
    let pool = common::test_pool().await;
    let repo = EntityRepository::new(pool);

    let found = repo.get_by_id(uuid::Uuid::new_v4()).await.unwrap();
    assert!(found.is_none());
}

#[tokio::test]
async fn test_search_text_by_title() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    create_test_entity(&pool, "Rust Programming Guide", &serde_json::json!({})).await;
    create_test_entity(&pool, "Cooking Recipes", &serde_json::json!({})).await;
    create_test_entity(&pool, "Rust async patterns", &serde_json::json!({})).await;

    let results = repo.search_text("rust", None, None, 10).await.unwrap();
    assert_eq!(results.len(), 2);
    assert!(
        results
            .iter()
            .all(|e| e.title.to_lowercase().contains("rust"))
    );
}

#[tokio::test]
async fn test_search_text_by_content() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    create_test_entity(
        &pool,
        "Note A",
        &serde_json::json!({"body": "PostgreSQL tips"}),
    )
    .await;
    create_test_entity(&pool, "Note B", &serde_json::json!({"body": "Rust lang"})).await;

    let results = repo
        .search_text("postgresql", None, None, 10)
        .await
        .unwrap();
    assert_eq!(results.len(), 1);
}

#[tokio::test]
async fn test_search_text_by_type() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    let task_id = common::get_seeded_type_id(&pool, "task").await;
    let note_id = common::get_seeded_type_id(&pool, "note").await;

    repo.create(
        task_id,
        "Task Alpha",
        &serde_json::json!({}),
        &serde_json::json!({}),
    )
    .await
    .unwrap();
    repo.create(
        note_id,
        "Note Alpha",
        &serde_json::json!({}),
        &serde_json::json!({}),
    )
    .await
    .unwrap();

    let results = repo
        .search_text("alpha", Some("task"), None, 10)
        .await
        .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "Task Alpha");
}

#[tokio::test]
async fn test_search_text_by_category() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    let task_id = common::get_seeded_type_id(&pool, "task").await;
    let note_id = common::get_seeded_type_id(&pool, "note").await;

    repo.create(
        task_id,
        "Operational Item",
        &serde_json::json!({}),
        &serde_json::json!({}),
    )
    .await
    .unwrap();
    repo.create(
        note_id,
        "Knowledge Item",
        &serde_json::json!({}),
        &serde_json::json!({}),
    )
    .await
    .unwrap();

    let results = repo
        .search_text("item", None, Some("operational"), 10)
        .await
        .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, "Operational Item");
}

#[tokio::test]
async fn test_update_entity() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    let type_id = common::get_seeded_type_id(&pool, "note").await;
    let entity = repo
        .create(
            type_id,
            "Original",
            &serde_json::json!({"v": 1}),
            &serde_json::json!({"tag": "old"}),
        )
        .await
        .unwrap();

    let new_content = serde_json::json!({"v": 2});
    let updated = repo
        .update(entity.id, Some(&new_content), None)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(updated.content_json, new_content);
    assert_eq!(updated.metadata_json, entity.metadata_json);
    assert!(updated.updated_at > entity.updated_at);
}

#[tokio::test]
async fn test_list_recent() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    let type_id = common::get_seeded_type_id(&pool, "note").await;
    for i in 1..=5 {
        repo.create(
            type_id,
            &format!("Entity {}", i),
            &serde_json::json!({}),
            &serde_json::json!({}),
        )
        .await
        .unwrap();
    }

    let recent = repo.list_recent(3).await.unwrap();
    assert_eq!(recent.len(), 3);
    assert!(recent[0].created_at >= recent[2].created_at);
}

#[tokio::test]
async fn test_upsert_embedding() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    let id = create_test_entity(&pool, "Vector Test", &serde_json::json!({"data": "test"})).await;

    let embedding = Vector::from(vec![0.0f32; 1536]);
    repo.upsert_embedding(id, &embedding).await.unwrap();

    let (count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM entity_embeddings WHERE entity_id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 1);
}

#[tokio::test]
async fn test_search_semantic_with_enough_data() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = EntityRepository::new(pool.clone());

    let type_id = common::get_seeded_type_id(&pool, "note").await;
    let target_embedding = Vector::from(vec![0.5f32; 1536]);

    for i in 0..120 {
        let entity = repo
            .create(
                type_id,
                &format!("Vec {}", i),
                &serde_json::json!({}),
                &serde_json::json!({}),
            )
            .await
            .unwrap();
        let emb = if i == 60 {
            target_embedding.clone()
        } else {
            Vector::from(vec![(i as f32) * 0.01; 1536])
        };
        repo.upsert_embedding(entity.id, &emb).await.unwrap();
    }

    let results = repo.search_semantic(&target_embedding, 5).await.unwrap();
    assert!(!results.is_empty());
}
