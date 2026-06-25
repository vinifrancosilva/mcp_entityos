use mcp_entityos::models::entity_type::CreateEntityTypeParams;
use mcp_entityos::repositories::type_repository::TypeRepository;
use mcp_entityos::services::type_service::TypeService;

mod common;

#[tokio::test]
async fn test_create_valid() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = TypeRepository::new(pool);
    let service = TypeService::new(repo);

    let result = service
        .create(CreateEntityTypeParams {
            name: "valid_type".into(),
            category: "knowledge".into(),
            description: Some("A valid type".into()),
            schema_json: None,
        })
        .await
        .unwrap();

    assert_eq!(result.name, "valid_type");
    assert_eq!(result.category, "knowledge");
}

#[tokio::test]
async fn test_create_invalid_category() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = TypeRepository::new(pool);
    let service = TypeService::new(repo);

    let result = service
        .create(CreateEntityTypeParams {
            name: "bad_cat".into(),
            category: "invalid".into(),
            description: None,
            schema_json: None,
        })
        .await;

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("knowledge"));
}

#[tokio::test]
async fn test_create_duplicate_name() {
    let pool = common::test_pool().await;
    common::serial_clean_db(&pool).await;
    let repo = TypeRepository::new(pool);
    let service = TypeService::new(repo);

    let params = CreateEntityTypeParams {
        name: "dup_name".into(),
        category: "operational".into(),
        description: None,
        schema_json: None,
    };

    service
        .create(CreateEntityTypeParams {
            name: "dup_name".into(),
            category: "operational".into(),
            description: None,
            schema_json: None,
        })
        .await
        .unwrap();

    let result = service.create(params).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("already exists"));
}

#[tokio::test]
async fn test_list_all_includes_seeds() {
    let pool = common::test_pool().await;
    let repo = TypeRepository::new(pool);
    let service = TypeService::new(repo);

    let types = service.list_all().await.unwrap();
    assert!(types.len() >= 17);
}
