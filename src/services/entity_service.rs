use crate::models::entity::{CreateEntityParams, Entity, EntityWithRelations};
use crate::repositories::entity_repository::EntityRepository;
use crate::repositories::relation_repository::RelationRepository;
use crate::repositories::type_repository::TypeRepository;
use crate::services::embedding_service::EmbeddingService;

#[derive(Clone)]
pub struct EntityService {
    repo: EntityRepository,
    type_repo: TypeRepository,
    relation_repo: RelationRepository,
    embedding_service: EmbeddingService,
}

impl EntityService {
    pub fn new(
        repo: EntityRepository,
        type_repo: TypeRepository,
        relation_repo: RelationRepository,
        embedding_service: EmbeddingService,
    ) -> Self {
        Self {
            repo,
            type_repo,
            relation_repo,
            embedding_service,
        }
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<EntityWithRelations>, sqlx::Error> {
        let entity = match self.repo.get_by_id(id).await? {
            Some(e) => e,
            None => return Ok(None),
        };

        let relations = self.relation_repo.list_for_entity(id).await?;
        let entity_type = self.type_repo.get_by_id(entity.type_id).await?;

        Ok(Some(EntityWithRelations {
            entity,
            relations,
            entity_type,
        }))
    }

    pub async fn create(&self, params: CreateEntityParams) -> Result<Entity, anyhow::Error> {
        let entity_type = self
            .type_repo
            .get_by_name(&params.type_name)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Entity type '{}' not found", params.type_name))?;

        let content = params.content_json.unwrap_or(serde_json::Value::Object(Default::default()));
        let metadata = params.metadata_json.unwrap_or(serde_json::Value::Object(Default::default()));

        let entity = self
            .repo
            .create(entity_type.id, &params.title, &content, &metadata)
            .await?;

        self.spawn_embedding_task(entity.id, entity.title.clone(), entity.content_json.clone());

        Ok(entity)
    }

    pub async fn update(
        &self,
        id: uuid::Uuid,
        content_json: Option<serde_json::Value>,
        metadata_json: Option<serde_json::Value>,
    ) -> Result<Option<Entity>, anyhow::Error> {
        let entity = self
            .repo
            .update(id, content_json.as_ref(), metadata_json.as_ref())
            .await?;

        if let Some(ref e) = entity {
            self.spawn_embedding_task(e.id, e.title.clone(), e.content_json.clone());
        }

        Ok(entity)
    }

    pub async fn list_recent(&self, limit: usize) -> Result<Vec<Entity>, sqlx::Error> {
        self.repo.list_recent(limit).await
    }

    fn spawn_embedding_task(
        &self,
        entity_id: uuid::Uuid,
        title: String,
        content: serde_json::Value,
    ) {
        let embedding_service = self.embedding_service.clone();
        let repo = self.repo.clone();

        tokio::spawn(async move {
            match embedding_service
                .generate_embedding(&title, &content)
                .await
            {
                Ok(embedding) => {
                    if let Err(e) = repo.upsert_embedding(entity_id, &embedding).await {
                        tracing::warn!(
                            entity_id = %entity_id,
                            error = %e,
                            "Failed to upsert embedding"
                        );
                    }
                }
                Err(e) => {
                    tracing::warn!(
                        entity_id = %entity_id,
                        error = %e,
                        "Failed to generate embedding"
                    );
                }
            }
        });
    }
}
