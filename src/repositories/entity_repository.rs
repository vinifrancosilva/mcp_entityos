use crate::models::entity::Entity;
use chrono::{DateTime, Utc};
use pgvector::Vector;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Clone)]
pub struct EntityRepository {
    pool: PgPool,
}

#[derive(Debug, FromRow)]
struct EntityWithDistance {
    id: Uuid,
    type_id: Uuid,
    title: String,
    content_json: serde_json::Value,
    metadata_json: serde_json::Value,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    distance: f64,
}

impl EntityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_by_id(&self, id: Uuid) -> Result<Option<Entity>, sqlx::Error> {
        sqlx::query_as::<_, Entity>("SELECT * FROM entities WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn search_text(
        &self,
        query: &str,
        type_name: Option<&str>,
        category: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Entity>, sqlx::Error> {
        if let Some(type_name) = type_name {
            sqlx::query_as::<_, Entity>(
                r#"SELECT e.* FROM entities e
                   JOIN entity_types t ON e.type_id = t.id
                   WHERE t.name = $1
                     AND e.search_vec @@ plainto_tsquery('portuguese', $2)
                   ORDER BY ts_rank(e.search_vec, plainto_tsquery('portuguese', $2)) DESC
                   LIMIT $3"#,
            )
            .bind(type_name)
            .bind(query)
            .bind(limit as i64)
            .fetch_all(&self.pool)
            .await
        } else if let Some(category) = category {
            sqlx::query_as::<_, Entity>(
                r#"SELECT e.* FROM entities e
                   JOIN entity_types t ON e.type_id = t.id
                   WHERE t.category = $1
                     AND e.search_vec @@ plainto_tsquery('portuguese', $2)
                   ORDER BY ts_rank(e.search_vec, plainto_tsquery('portuguese', $2)) DESC
                   LIMIT $3"#,
            )
            .bind(category)
            .bind(query)
            .bind(limit as i64)
            .fetch_all(&self.pool)
            .await
        } else {
            sqlx::query_as::<_, Entity>(
                r#"SELECT * FROM entities
                   WHERE search_vec @@ plainto_tsquery('portuguese', $1)
                   ORDER BY ts_rank(search_vec, plainto_tsquery('portuguese', $1)) DESC
                   LIMIT $2"#,
            )
            .bind(query)
            .bind(limit as i64)
            .fetch_all(&self.pool)
            .await
        }
    }

    pub async fn search_semantic(
        &self,
        embedding: &Vector,
        limit: usize,
    ) -> Result<Vec<(Entity, f64)>, sqlx::Error> {
        let rows = sqlx::query_as::<_, EntityWithDistance>(
            r#"SELECT e.*, emb.embedding <=> $1 AS distance
               FROM entities e
               JOIN entity_embeddings emb ON e.id = emb.entity_id
               ORDER BY emb.embedding <=> $1
               LIMIT $2"#,
        )
        .bind(embedding)
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|r| {
                (
                    Entity {
                        id: r.id,
                        type_id: r.type_id,
                        title: r.title,
                        content_json: r.content_json,
                        metadata_json: r.metadata_json,
                        created_at: r.created_at,
                        updated_at: r.updated_at,
                    },
                    r.distance,
                )
            })
            .collect())
    }

    pub async fn create(
        &self,
        type_id: Uuid,
        title: &str,
        content_json: &serde_json::Value,
        metadata_json: &serde_json::Value,
    ) -> Result<Entity, sqlx::Error> {
        sqlx::query_as::<_, Entity>(
            r#"INSERT INTO entities (type_id, title, content_json, metadata_json)
               VALUES ($1, $2, $3, $4)
               RETURNING *"#,
        )
        .bind(type_id)
        .bind(title)
        .bind(content_json)
        .bind(metadata_json)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn update(
        &self,
        id: Uuid,
        content_json: Option<&serde_json::Value>,
        metadata_json: Option<&serde_json::Value>,
    ) -> Result<Option<Entity>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        let current =
            sqlx::query_as::<_, Entity>("SELECT * FROM entities WHERE id = $1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;

        let current = match current {
            Some(e) => e,
            None => return Ok(None),
        };

        let content = content_json.unwrap_or(&current.content_json);
        let metadata = metadata_json.unwrap_or(&current.metadata_json);

        let result = sqlx::query_as::<_, Entity>(
            r#"UPDATE entities
               SET content_json = $2, metadata_json = $3, updated_at = now()
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(content)
        .bind(metadata)
        .fetch_optional(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(result)
    }

    pub async fn upsert_embedding(
        &self,
        entity_id: Uuid,
        embedding: &Vector,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"INSERT INTO entity_embeddings (entity_id, embedding)
               VALUES ($1, $2)
               ON CONFLICT (entity_id) DO UPDATE SET embedding = $2"#,
        )
        .bind(entity_id)
        .bind(embedding)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_recent(&self, limit: usize) -> Result<Vec<Entity>, sqlx::Error> {
        sqlx::query_as::<_, Entity>("SELECT * FROM entities ORDER BY updated_at DESC LIMIT $1")
            .bind(limit as i64)
            .fetch_all(&self.pool)
            .await
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM entities WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    pub async fn list_by_type_name(
        &self,
        type_name: &str,
        limit: i64,
    ) -> Result<Vec<Entity>, sqlx::Error> {
        sqlx::query_as::<_, Entity>(
            r#"SELECT e.* FROM entities e
               JOIN entity_types t ON e.type_id = t.id
               WHERE t.name = $1
               ORDER BY e.title
               LIMIT $2"#,
        )
        .bind(type_name)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
    }
}
