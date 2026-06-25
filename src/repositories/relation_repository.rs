use crate::models::entity::RelatedEntity;
use crate::models::entity_relation::{CreateRelationParams, EntityRelation, RelationType};
use sqlx::AssertSqlSafe;
use sqlx::PgPool;
use uuid::Uuid;

fn build_graph_query(direction: &str, has_relation_filter: bool) -> String {
    let rel_filter = if has_relation_filter {
        "AND er.relation_type = $3"
    } else {
        ""
    };
    let limit_param = if has_relation_filter { "$4" } else { "$3" };

    match direction {
        "outgoing" => format!(
            "WITH RECURSIVE entity_graph AS ( \
                SELECT \
                    er.target_entity_id as related_id, \
                    er.relation_type, \
                    1 as depth, \
                    CAST('outgoing' AS TEXT) as direction \
                FROM entity_relations er \
                WHERE er.source_entity_id = $1 {} \
                \
                UNION \
                \
                SELECT \
                    er.target_entity_id, \
                    er.relation_type, \
                    eg.depth + 1, \
                    CAST('outgoing' AS TEXT) \
                FROM entity_relations er \
                JOIN entity_graph eg ON er.source_entity_id = eg.related_id \
                WHERE eg.depth < $2 {} \
            ) \
            SELECT * FROM ( \
                SELECT DISTINCT ON (e.id) e.*, eg.relation_type, eg.depth, eg.direction \
                FROM entity_graph eg \
                JOIN entities e ON e.id = eg.related_id \
                WHERE eg.related_id != $1 \
                ORDER BY e.id, eg.depth ASC \
            ) sub \
            ORDER BY sub.depth ASC, sub.updated_at DESC \
            LIMIT {}",
            rel_filter, rel_filter, limit_param
        ),
        "incoming" => format!(
            "WITH RECURSIVE entity_graph AS ( \
                SELECT \
                    er.source_entity_id as related_id, \
                    er.relation_type, \
                    1 as depth, \
                    CAST('incoming' AS TEXT) as direction \
                FROM entity_relations er \
                WHERE er.target_entity_id = $1 {} \
                \
                UNION \
                \
                SELECT \
                    er.source_entity_id, \
                    er.relation_type, \
                    eg.depth + 1, \
                    CAST('incoming' AS TEXT) \
                FROM entity_relations er \
                JOIN entity_graph eg ON er.target_entity_id = eg.related_id \
                WHERE eg.depth < $2 {} \
            ) \
            SELECT * FROM ( \
                SELECT DISTINCT ON (e.id) e.*, eg.relation_type, eg.depth, eg.direction \
                FROM entity_graph eg \
                JOIN entities e ON e.id = eg.related_id \
                WHERE eg.related_id != $1 \
                ORDER BY e.id, eg.depth ASC \
            ) sub \
            ORDER BY sub.depth ASC, sub.updated_at DESC \
            LIMIT {}",
            rel_filter, rel_filter, limit_param
        ),
        _ => format!(
            "WITH RECURSIVE entity_graph AS ( \
                SELECT \
                    CASE WHEN er.source_entity_id = $1 THEN er.target_entity_id ELSE er.source_entity_id END as related_id, \
                    er.relation_type, \
                    1 as depth, \
                    CAST(CASE WHEN er.source_entity_id = $1 THEN 'outgoing' ELSE 'incoming' END AS TEXT) as direction \
                FROM entity_relations er \
                WHERE (er.source_entity_id = $1 OR er.target_entity_id = $1) {} \
                \
                UNION \
                \
                SELECT \
                    CASE WHEN er.source_entity_id = eg.related_id THEN er.target_entity_id ELSE er.source_entity_id END, \
                    er.relation_type, \
                    eg.depth + 1, \
                    eg.direction \
                FROM entity_relations er \
                JOIN entity_graph eg ON (er.source_entity_id = eg.related_id OR er.target_entity_id = eg.related_id) \
                WHERE eg.depth < $2 {} \
            ) \
            SELECT * FROM ( \
                SELECT DISTINCT ON (e.id) e.*, eg.relation_type, eg.depth, eg.direction \
                FROM entity_graph eg \
                JOIN entities e ON e.id = eg.related_id \
                WHERE eg.related_id != $1 \
                ORDER BY e.id, eg.depth ASC \
            ) sub \
            ORDER BY sub.depth ASC, sub.updated_at DESC \
            LIMIT {}",
            rel_filter, rel_filter, limit_param
        ),
    }
}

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
               RETURNING *"#,
        )
        .bind(params.source_entity_id)
        .bind(params.target_entity_id)
        .bind(&params.relation_type)
        .fetch_one(&self.pool)
        .await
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

    pub async fn find_related_entities(
        &self,
        entity_id: Uuid,
        relation_type: Option<RelationType>,
        direction: &str,
        depth: u32,
        limit: usize,
    ) -> Result<Vec<RelatedEntity>, sqlx::Error> {
        let has_filter = relation_type.is_some();
        let query = build_graph_query(direction, has_filter);
        let depth_i32 = depth as i32;
        let limit_i64 = limit as i64;

        if let Some(rt) = relation_type {
            sqlx::query_as::<_, RelatedEntity>(AssertSqlSafe(query))
                .bind(entity_id)
                .bind(depth_i32)
                .bind(rt)
                .bind(limit_i64)
                .fetch_all(&self.pool)
                .await
        } else {
            sqlx::query_as::<_, RelatedEntity>(AssertSqlSafe(query))
                .bind(entity_id)
                .bind(depth_i32)
                .bind(limit_i64)
                .fetch_all(&self.pool)
                .await
        }
    }
}
