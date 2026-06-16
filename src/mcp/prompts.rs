use crate::services::type_service::TypeService;

pub async fn guide_prompt(type_service: &TypeService) -> String {
    let types = type_service.list_all().await.ok();

    let type_list = types
        .as_ref()
        .map(|t| {
            t.iter()
                .map(|tt| format!("- {} ({}) — {}", tt.name, tt.category, tt.description))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_else(|| "No entity types available".to_string());

    format!(
        r#"# EntityOS — Knowledge Operating System

You are interacting with EntityOS, a persistent knowledge graph for AI agents.

## Core Concepts

- **Everything is an Entity.** All information is stored as entities with types, not in domain-specific tables.
- **Relationships are key.** Prefer creating relations between entities over duplicating information.
- **Search before creating.** Always search for existing entities before creating new ones to avoid duplicates.

## Entity Categories

- **Knowledge** — Informational entities (persistent, accumulative)
- **Operational** — Actionable entities (stateful, trackable)

## Available Entity Types

{type_list}

## Workflow

1. Determine if information should persist beyond this conversation.
2. Decide category: Knowledge or Operational.
3. Search for existing entities (search_entities).
4. Update existing or create new entity.
5. Create meaningful relationships between entities.

## Tools

Use the available MCP tools to interact with EntityOS:
- search_entities — Find existing entities (text + semantic search)
- create_entity — Create a new entity
- update_entity — Update an existing entity
- upsert_entity — Search then update or create
- get_entity — Retrieve entity with its relations
- create_relation — Link two entities
- remove_relation — Remove a link
- list_entity_types — List all available types
- create_entity_type — Define a new type
- update_entity_type — Modify a type

## Resources

- entity://ontology — Full ontology overview
- entity://types — All entity types with schemas
- entity://schema — Domain schemas
- entity://recent — Recently modified entities
- entity://graph — Graph overview and statistics
"#
    )
}
