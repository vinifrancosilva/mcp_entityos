use crate::models::entity_relation::{CreateRelationParams, EntityRelation};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct RelationRepository {
    pool: PgPool,
}

impl RelationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        params: &CreateRelationParams,
    ) -> Result<EntityRelation, sqlx::Error> {
        sqlx::query_as::<_, EntityRelation>(
            r#"INSERT INTO entity_relations (source_entity_id, target_entity_id, relation_type)
               VALUES ($1, $2, $3)
               ON CONFLICT (source_entity_id, target_entity_id, relation_type) DO NOTHING
               RETURNING *"#,
        )
        .bind(params.source_entity_id)
        .bind(params.target_entity_id)
        .bind(&params.relation_type)
        .fetch_optional(&self.pool)
        .await
        .map(|r| r.expect("relation should exist after insert"))
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM entity_relations WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<EntityRelation>, sqlx::Error> {
        sqlx::query_as::<_, EntityRelation>("SELECT * FROM entity_relations WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn list_for_entity(
        &self,
        entity_id: Uuid,
    ) -> Result<Vec<EntityRelation>, sqlx::Error> {
        sqlx::query_as::<_, EntityRelation>(
            r#"SELECT * FROM entity_relations
               WHERE source_entity_id = $1 OR target_entity_id = $1
               ORDER BY created_at"#,
        )
        .bind(entity_id)
        .fetch_all(&self.pool)
        .await
    }
}
