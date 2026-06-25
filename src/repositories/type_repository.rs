use sqlx::PgPool;

use crate::models::entity_type::{CreateEntityTypeParams, EntityType};

#[derive(Clone)]
pub struct TypeRepository {
    pool: PgPool,
}

impl TypeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_all(&self) -> Result<Vec<EntityType>, sqlx::Error> {
        sqlx::query_as::<_, EntityType>("SELECT * FROM entity_types ORDER BY category, name")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<EntityType>, sqlx::Error> {
        sqlx::query_as::<_, EntityType>("SELECT * FROM entity_types WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn get_by_name(&self, name: &str) -> Result<Option<EntityType>, sqlx::Error> {
        sqlx::query_as::<_, EntityType>("SELECT * FROM entity_types WHERE name = $1")
            .bind(name)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn create(&self, params: &CreateEntityTypeParams) -> Result<EntityType, sqlx::Error> {
        sqlx::query_as::<_, EntityType>(
            r#"INSERT INTO entity_types (name, category, description, schema_json)
               VALUES ($1, $2, $3, $4)
               RETURNING *"#,
        )
        .bind(&params.name)
        .bind(&params.category)
        .bind(params.description.as_deref().unwrap_or(""))
        .bind(
            params
                .schema_json
                .as_ref()
                .unwrap_or(&serde_json::Value::Object(Default::default())),
        )
        .fetch_one(&self.pool)
        .await
    }

    pub async fn update(
        &self,
        id: uuid::Uuid,
        description: Option<&str>,
        schema_json: Option<&serde_json::Value>,
    ) -> Result<Option<EntityType>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        let current =
            sqlx::query_as::<_, EntityType>("SELECT * FROM entity_types WHERE id = $1 FOR UPDATE")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;

        let current = match current {
            Some(t) => t,
            None => return Ok(None),
        };

        let description = description.unwrap_or(&current.description);
        let schema = schema_json.unwrap_or(&current.schema_json);

        let result = sqlx::query_as::<_, EntityType>(
            r#"UPDATE entity_types SET description = $2, schema_json = $3
               WHERE id = $1
               RETURNING *"#,
        )
        .bind(id)
        .bind(description)
        .bind(schema)
        .fetch_optional(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(result)
    }
}
