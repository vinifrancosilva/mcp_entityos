use crate::models::entity_relation::{CreateRelationParams, EntityRelation};
use crate::repositories::entity_repository::EntityRepository;
use crate::repositories::relation_repository::RelationRepository;

#[derive(Clone)]
pub struct RelationService {
    repo: RelationRepository,
    entity_repo: EntityRepository,
}

impl RelationService {
    pub fn new(repo: RelationRepository, entity_repo: EntityRepository) -> Self {
        Self { repo, entity_repo }
    }

    pub async fn create(&self, params: CreateRelationParams) -> Result<EntityRelation, anyhow::Error> {
        if params.source_entity_id == params.target_entity_id {
            anyhow::bail!("Cannot create a relation from an entity to itself");
        }

        let source = self.entity_repo.get_by_id(params.source_entity_id).await?;
        if source.is_none() {
            anyhow::bail!("Source entity not found: {}", params.source_entity_id);
        }

        let target = self.entity_repo.get_by_id(params.target_entity_id).await?;
        if target.is_none() {
            anyhow::bail!("Target entity not found: {}", params.target_entity_id);
        }

        Ok(self.repo.create(&params).await?)
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<bool, sqlx::Error> {
        self.repo.delete(id).await
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<EntityRelation>, sqlx::Error> {
        self.repo.get_by_id(id).await
    }

    pub async fn list_for_entity(
        &self,
        entity_id: uuid::Uuid,
    ) -> Result<Vec<EntityRelation>, sqlx::Error> {
        self.repo.list_for_entity(entity_id).await
    }
}
