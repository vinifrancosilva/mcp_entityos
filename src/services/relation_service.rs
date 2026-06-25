use crate::models::entity::RelatedEntity;
use crate::models::entity_relation::{CreateRelationParams, EntityRelation, RelationType};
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

    pub async fn create(
        &self,
        params: CreateRelationParams,
    ) -> Result<EntityRelation, anyhow::Error> {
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

    pub async fn get_related_entities(
        &self,
        entity_id: uuid::Uuid,
        relation_type: Option<RelationType>,
        direction: &str,
        depth: u32,
        limit: usize,
    ) -> Result<Vec<RelatedEntity>, anyhow::Error> {
        match direction {
            "outgoing" | "incoming" | "both" => {}
            _ => anyhow::bail!(
                "Invalid direction '{}'. Must be 'outgoing', 'incoming', or 'both'",
                direction
            ),
        }

        if depth == 0 {
            anyhow::bail!("Depth must be at least 1");
        }
        if limit == 0 {
            anyhow::bail!("Limit must be at least 1");
        }

        let entity = self.entity_repo.get_by_id(entity_id).await?;
        if entity.is_none() {
            anyhow::bail!("Entity not found: {}", entity_id);
        }

        Ok(self
            .repo
            .find_related_entities(entity_id, relation_type, direction, depth, limit)
            .await?)
    }
}
