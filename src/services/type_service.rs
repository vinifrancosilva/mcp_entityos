use crate::repositories::type_repository::TypeRepository;

use crate::models::entity_type::{CreateEntityTypeParams, EntityType};

#[derive(Clone)]
pub struct TypeService {
    repo: TypeRepository,
}

impl TypeService {
    pub fn new(repo: TypeRepository) -> Self {
        Self { repo }
    }

    pub async fn list_all(&self) -> Result<Vec<EntityType>, sqlx::Error> {
        self.repo.list_all().await
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<EntityType>, sqlx::Error> {
        self.repo.get_by_id(id).await
    }

    pub async fn get_by_name(&self, name: &str) -> Result<Option<EntityType>, sqlx::Error> {
        self.repo.get_by_name(name).await
    }

    pub async fn create(
        &self,
        params: CreateEntityTypeParams,
    ) -> Result<EntityType, anyhow::Error> {
        if params.category != "knowledge" && params.category != "operational" {
            anyhow::bail!("Category must be 'knowledge' or 'operational'");
        }

        if let Some(existing) = self.repo.get_by_name(&params.name).await? {
            anyhow::bail!(
                "Entity type '{}' already exists (id: {})",
                params.name,
                existing.id
            );
        }

        Ok(self.repo.create(&params).await?)
    }

    pub async fn update(
        &self,
        id: uuid::Uuid,
        description: Option<&str>,
        schema_json: Option<&serde_json::Value>,
    ) -> Result<Option<EntityType>, sqlx::Error> {
        self.repo.update(id, description, schema_json).await
    }
}
