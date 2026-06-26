use sqlx::PgPool;
use std::sync::LazyLock;
use tokio::sync::Mutex;

const TEST_DATABASE_URL: &str = "postgres://postgres:postgres@localhost:5432/entityos_test";

static DB_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

pub async fn test_pool() -> PgPool {
    let pool = PgPool::connect(TEST_DATABASE_URL)
        .await
        .expect("Failed to connect to test database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Migration failed");

    pool
}

pub async fn serial_clean_db(pool: &PgPool) {
    let _guard = DB_LOCK.lock().await;
    sqlx::query("TRUNCATE entity_embeddings, entity_relations, entities, entity_types CASCADE")
        .execute(pool)
        .await
        .expect("Failed to clean database");

    sqlx::query(
        r#"
        INSERT INTO entity_types (name, category, description, schema_json) VALUES
        ('task', 'operational', 'An executable activity that needs to be completed.', '{"properties":{"status":{"type":"string","enum":["pending","in_progress","completed","cancelled"]},"priority":{"type":"string","enum":["low","medium","high","critical"]},"due_date":{"type":"string","format":"date"},"assignee":{"type":"string"}}}'),
        ('project', 'operational', 'A collection of related tasks with a defined goal.', '{"properties":{"status":{"type":"string","enum":["active","completed","on_hold","cancelled"]},"start_date":{"type":"string","format":"date"},"end_date":{"type":"string","format":"date"},"description":{"type":"string"}}}'),
        ('goal', 'operational', 'A desired outcome or objective to work towards.', '{"properties":{"status":{"type":"string","enum":["active","achieved","abandoned"]},"target_date":{"type":"string","format":"date"},"progress":{"type":"integer","minimum":0,"maximum":100},"description":{"type":"string"}}}'),
        ('habit', 'operational', 'A recurring activity to be performed regularly.', '{"properties":{"frequency":{"type":"string","enum":["daily","weekly","monthly"]},"streak":{"type":"integer"},"target_count":{"type":"integer"},"description":{"type":"string"}}}'),
        ('reminder', 'operational', 'A time-based notification for an event or task.', '{"properties":{"remind_at":{"type":"string","format":"date-time"},"recurrence":{"type":"string"},"description":{"type":"string"}}}'),
        ('workflow', 'operational', 'A sequence of steps or stages for a process.', '{"properties":{"stages":{"type":"array","items":{"type":"string"}},"current_stage":{"type":"integer"},"description":{"type":"string"}}}'),
        ('milestone', 'operational', 'A significant checkpoint within a project.', '{"properties":{"date":{"type":"string","format":"date"},"status":{"type":"string","enum":["pending","reached"]},"description":{"type":"string"}}}'),
        ('Domain', 'operational', 'A Domain represents a logical entry point into the knowledge graph. It is a regular entity that the MCP protocol interprets as a graph navigation starting point.', '{"type": "object", "properties": {}}'),
        ('note', 'knowledge', 'A general informational note.', '{"properties":{"body":{"type":"string"},"tags":{"type":"array","items":{"type":"string"}}}}'),
        ('recipe', 'knowledge', 'A structured cooking recipe.', '{"properties":{"ingredients":{"type":"array","items":{"type":"object","properties":{"name":{"type":"string"},"quantity":{"type":"string"}}}},"steps":{"type":"array","items":{"type":"string"}},"prep_time":{"type":"string"},"cook_time":{"type":"string"},"servings":{"type":"integer"}}}'),
        ('book', 'knowledge', 'Information about a book.', '{"properties":{"author":{"type":"string"},"isbn":{"type":"string"},"status":{"type":"string","enum":["want_to_read","reading","finished"]},"rating":{"type":"integer","minimum":1,"maximum":5},"summary":{"type":"string"}}}'),
        ('article', 'knowledge', 'A reference to an article or blog post.', '{"properties":{"url":{"type":"string","format":"uri"},"author":{"type":"string"},"published_date":{"type":"string","format":"date"},"summary":{"type":"string"},"tags":{"type":"array","items":{"type":"string"}}}}'),
        ('concept', 'knowledge', 'An abstract idea or mental model.', '{"properties":{"definition":{"type":"string"},"related_concepts":{"type":"array","items":{"type":"string"}},"domain":{"type":"string"}}}'),
        ('idea', 'knowledge', 'A creative thought or suggestion.', '{"properties":{"description":{"type":"string"},"feasibility":{"type":"string","enum":["unknown","feasible","not_feasible"]},"tags":{"type":"array","items":{"type":"string"}}}}'),
        ('document', 'knowledge', 'A formal written document.', '{"properties":{"content":{"type":"string"},"format":{"type":"string"},"version":{"type":"string"},"tags":{"type":"array","items":{"type":"string"}}}}'),
        ('meeting_note', 'knowledge', 'Notes captured during a meeting.', '{"properties":{"attendees":{"type":"array","items":{"type":"string"}},"date":{"type":"string","format":"date"},"agenda":{"type":"string"},"decisions":{"type":"array","items":{"type":"string"}},"action_items":{"type":"array","items":{"type":"string"}}}}'),
        ('research', 'knowledge', 'Research findings or investigation notes.', '{"properties":{"topic":{"type":"string"},"methodology":{"type":"string"},"findings":{"type":"string"},"references":{"type":"array","items":{"type":"string"}},"status":{"type":"string","enum":["active","completed","archived"]}}}'),
        ('reference', 'knowledge', 'A general reference or citation.', '{"properties":{"source":{"type":"string"},"url":{"type":"string","format":"uri"},"excerpt":{"type":"string"},"tags":{"type":"array","items":{"type":"string"}}}}')
        ON CONFLICT (name) DO NOTHING
        "#,
    )
    .execute(pool)
    .await
    .expect("Failed to re-seed entity types");
}

#[allow(dead_code)]
pub async fn get_seeded_type_id(pool: &PgPool, name: &str) -> uuid::Uuid {
    let row: (uuid::Uuid,) = sqlx::query_as("SELECT id FROM entity_types WHERE name = $1")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|_| panic!("Seeded type '{}' not found", name));

    row.0
}
