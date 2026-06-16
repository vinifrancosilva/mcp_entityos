use mcp_entityos::models::entity_type::CreateEntityTypeParams;
use mcp_entityos::repositories::type_repository::TypeRepository;

mod common;

#[tokio::test]
async fn test_list_all_includes_seeds() {
    let pool = common::test_pool().await;
    let repo = TypeRepository::new(pool);

    let types = repo.list_all().await.unwrap();
    assert!(types.len() >= 17, "Should have at least 17 seeded types");
    assert!(types.iter().any(|t| t.name == "task"));
    assert!(types.iter().any(|t| t.name == "note"));
}

#[tokio::test]
async fn test_create_type() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = TypeRepository::new(pool);

    let created = repo
        .create(&CreateEntityTypeParams {
            name: "test_type".into(),
            category: "knowledge".into(),
            description: Some("A test type".into()),
            schema_json: Some(serde_json::json!({"properties": {"key": {"type": "string"}}})),
        })
        .await
        .unwrap();

    assert_eq!(created.name, "test_type");
    assert_eq!(created.category, "knowledge");
    assert_eq!(created.description, "A test type");
    assert!(!created.schema_json.as_object().unwrap().is_empty());
    assert!(!created.id.is_nil());
}

#[tokio::test]
async fn test_get_by_name_found() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = TypeRepository::new(pool);

    repo.create(&CreateEntityTypeParams {
        name: "find_me".into(),
        category: "operational".into(),
        description: None,
        schema_json: None,
    })
    .await
    .unwrap();

    let found = repo.get_by_name("find_me").await.unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap().name, "find_me");
}

#[tokio::test]
async fn test_get_by_name_not_found() {
    let pool = common::test_pool().await;
    let repo = TypeRepository::new(pool);

    let found = repo.get_by_name("nonexistent").await.unwrap();
    assert!(found.is_none());
}

#[tokio::test]
async fn test_get_by_id() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = TypeRepository::new(pool);

    let created = repo
        .create(&CreateEntityTypeParams {
            name: "by_id_test".into(),
            category: "knowledge".into(),
            description: None,
            schema_json: None,
        })
        .await
        .unwrap();

    let found = repo.get_by_id(created.id).await.unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap().name, "by_id_test");
}

#[tokio::test]
async fn test_create_duplicate_name_fails() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = TypeRepository::new(pool);

    let params = CreateEntityTypeParams {
        name: "duplicate_me".into(),
        category: "knowledge".into(),
        description: None,
        schema_json: None,
    };

    repo.create(&params).await.unwrap();
    let result = repo.create(&params).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_update_type() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = TypeRepository::new(pool);

    let created = repo
        .create(&CreateEntityTypeParams {
            name: "update_me".into(),
            category: "knowledge".into(),
            description: Some("original".into()),
            schema_json: None,
        })
        .await
        .unwrap();

    let new_schema = serde_json::json!({"updated": true});
    let updated = repo
        .update(created.id, Some("updated description"), Some(&new_schema))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(updated.description, "updated description");
    assert_eq!(updated.schema_json, new_schema);
}
