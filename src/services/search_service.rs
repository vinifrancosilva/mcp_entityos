use std::collections::HashSet;

use crate::models::entity::Entity;
use crate::repositories::entity_repository::EntityRepository;
use crate::services::embedding_service::EmbeddingService;

#[derive(Clone)]
pub struct SearchService {
    entity_repo: EntityRepository,
    embedding_service: EmbeddingService,
}

impl SearchService {
    pub fn new(entity_repo: EntityRepository, embedding_service: EmbeddingService) -> Self {
        Self {
            entity_repo,
            embedding_service,
        }
    }

    pub async fn search(
        &self,
        query: &str,
        type_name: Option<&str>,
        category: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Entity>, anyhow::Error> {
        let mut results: Vec<Entity> = Vec::new();
        let mut seen: HashSet<uuid::Uuid> = HashSet::new();

        let text_results = self
            .entity_repo
            .search_text(query, type_name, category, limit)
            .await?;

        for entity in text_results {
            if seen.insert(entity.id) {
                results.push(entity);
            }
        }

        if results.len() < limit {
            match self
                .embedding_service
                .generate_embedding(query, &serde_json::Value::String(query.to_string()))
                .await
            {
                Ok(embedding) => match self.entity_repo.search_semantic(&embedding, limit).await {
                    Ok(semantic_results) => {
                        for (entity, _distance) in semantic_results {
                            if seen.insert(entity.id) && results.len() < limit {
                                results.push(entity);
                            }
                        }
                    }
                    Err(e) => {
                        tracing::warn!("Semantic search failed: {e}");
                    }
                },
                Err(e) => {
                    tracing::warn!("Failed to generate query embedding: {e}");
                }
            }
        }

        Ok(results)
    }

    pub async fn list_recent(&self, limit: usize) -> Result<Vec<Entity>, sqlx::Error> {
        self.entity_repo.list_recent(limit).await
    }

    pub async fn list_by_type_name(
        &self,
        type_name: &str,
        limit: usize,
    ) -> Result<Vec<Entity>, sqlx::Error> {
        self.entity_repo
            .list_by_type_name(type_name, limit as i64)
            .await
    }
}
