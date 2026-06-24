# AGENTS.md

# EntityOS

EntityOS is a Knowledge Operating System for AI Agents.

EntityOS provides:

* Long-term memory
* Knowledge management
* Operational planning
* Semantic retrieval
* Relationship management
* Context expansion

through a unified Entity Model.

The primary goal is to build a persistent knowledge graph that can evolve without requiring structural database changes.

---

# Core Philosophy

EntityOS is not a collection of applications.

EntityOS is not a note-taking system.

EntityOS is not a task manager.

EntityOS is a persistent knowledge graph.

The system should model:

* entities
* relationships
* context
* semantics

instead of applications.

---

# Fundamental Rules

## Rule 1

Everything is an Entity.

Never create domain-specific tables such as:

* tasks
* notes
* recipes
* contacts
* projects
* books

All concepts are represented through Entity Types.

---

## Rule 2

When in doubt, create relationships instead of duplicating information.

Relationships are more valuable than duplicated context.

Prefer:

Task -> belongs_to -> Project

instead of repeatedly storing project information inside multiple entities.

---

## Rule 3

The system evolves through semantics.

The system should grow through:

* new entity types
* new schemas
* new relationships

The system should NOT grow through new tables.

---

## Rule 4

Search before creating.

Before creating a new entity:

1. Search existing entities.
2. Search semantically similar entities.
3. Determine whether update is preferable.

Avoid duplicates whenever possible.

---

## Rule 5

Prefer structured information.

Prefer:

{
"status": "pending",
"priority": "high"
}

instead of:

"Important pending task."

---

# Entity Categories

Every Entity Type must belong to one of two categories.

---

## Knowledge Entities

Represent information that should be known.

Examples:

* note
* recipe
* book
* article
* concept
* idea
* document
* meeting_note
* research
* reference

Characteristics:

* informational
* persistent
* accumulative
* contextual

Knowledge Entities generally do not require execution.

---

## Operational Entities

Represent information that requires action.

Examples:

* task
* project
* goal
* habit
* reminder
* workflow
* milestone

Characteristics:

* actionable
* stateful
* trackable
* executable

Operational Entities generally require execution.

---

# Data Architecture

## entity_types

Represents available entity types.

Fields:

* id
* name
* category
* description
* schema_json
* created_at

Example:

name = task

category = operational

description = Executable activity.

---

Example:

name = recipe

category = knowledge

description = Structured cooking recipe.

---

## entities

Represents any persisted item.

Fields:

* id
* type_id
* title
* content_json
* metadata_json
* created_at
* updated_at

---

### title

Human-readable identifier.

Examples:

* Renew Passport
* PostgreSQL Notes
* Chicken Curry Recipe

---

### content_json

Stores domain-specific content.

Example:

{
"status": "pending",
"due_date": "2026-07-01"
}

or

{
"ingredients": [],
"steps": []
}

---

### metadata_json

Stores operational metadata.

Examples:

{
"tags": ["database"],
"importance": 8,
"source": "user"
}

---

## entity_relations

Represents graph connections.

Fields:

* id
* source_entity_id
* target_entity_id
* relation_type
* created_at

Examples:

* belongs_to
* references
* depends_on
* supports
* uses
* related_to
* generated_from
* derived_from
* blocks
* implements

---

## entity_embeddings

Stores semantic vectors.

Fields:

* entity_id
* embedding

Purpose:

* semantic retrieval
* similarity search
* context expansion

Implementation:

pgvector

---

# Technology Stack

## Language

Rust (stable)

---

## Runtime

Tokio

Purpose:

* async execution
* MCP processing
* database operations
* background jobs

---

## HTTP Framework

Axum

Purpose:

* Streamable HTTP transport
* SSE support
* diagnostics
* health endpoints

---

## Database

PostgreSQL

Purpose:

* primary persistence
* JSONB support
* transactions
* graph storage

---

## Vector Search

pgvector

Purpose:

* semantic search
* similarity ranking
* context expansion

---

## Database Layer

SQLx

Requirements:

* explicit SQL
* migrations via SQLx
* compile-time query validation when possible

Avoid heavy ORM patterns.

---

## Serialization

Serde

Serde JSON

---

## Logging

Tracing

Tracing Subscriber

Requirements:

* structured logs
* request tracing
* tool execution tracing

---

# MCP Architecture

EntityOS is exposed through MCP.

The MCP layer is an adapter.

The business domain must never depend on MCP internals.

---

## MCP SDK

Use the official Rust MCP SDK.

The SDK should be used for:

* tool registration
* resource registration
* prompt registration
* transport integration

Do not implement MCP protocol primitives manually unless required.

---

## MCP Transport

Preferred transport:

Streamable HTTP

Secondary support:

SSE

Avoid stdio transport.

EntityOS is intended to operate as a network service.

---

# Internal Architecture

Recommended structure:

entityos/

├── src/
│
├── mcp/
│   ├── tools/
│   ├── resources/
│   └── prompts/
│
├── services/
│   ├── entity_service.rs
│   ├── relation_service.rs
│   ├── search_service.rs
│   └── type_service.rs
│
├── repositories/
│   ├── entity_repository.rs
│   ├── relation_repository.rs
│   └── type_repository.rs
│
├── models/
│
├── db/
│   └── migrations/
│
└── main.rs

---

# Service Layer Responsibilities

Services contain business logic.

Examples:

* duplicate prevention
* semantic validation
* relationship creation
* schema validation
* entity enrichment

Services should not contain transport logic.

---

# Repository Layer Responsibilities

Repositories contain persistence logic.

Repositories:

* read data
* write data
* execute queries

Repositories should not contain business rules.

---

# MCP Tools

The following tools should be exposed.

---

## get_entity

Retrieve a specific entity.

Inputs:

* entity_id

---

## search_entities

Search entities.

Inputs:

* query
* type (optional)
* category (optional)
* limit (optional)

Supports:

* text search
* semantic search
* hybrid search

---

## create_entity

Create a new entity.

Inputs:

* type
* title
* content
* metadata

---

## update_entity

Update an existing entity.

Inputs:

* entity_id
* content
* metadata

---

## upsert_entity

Optional convenience operation.

The implementation may:

* search
* update existing
* create new

depending on context.

---

## create_relation

Create relationship.

Inputs:

* source_entity_id
* target_entity_id
* relation_type

---

## remove_relation

Remove relationship.

Inputs:

* relation_id

---

## list_entity_types

List available types.

---

## create_entity_type

Create a new type.

Inputs:

* name
* category
* description
* schema

---

## update_entity_type

Update an existing type.

Inputs:

* type_id
* description
* schema

---

# MCP Resources

Resources exist to help agents discover the ontology.

Resources reduce prompt complexity.

---

## entity://ontology

Returns:

* entity types
* categories
* relationship types

This resource should always exist.

---

## entity://types

Returns all entity types.

---

## entity://schema

Returns domain schemas.

---

## entity://recent

Returns recently modified entities.

---

## entity://graph

Returns graph overview information.

---

# Agent Workflow

When processing a request:

## Step 1

Determine whether persistence is required.

Question:

Should this information survive the current conversation?

If no:

Respond normally.

If yes:

Continue.

---

## Step 2

Determine category.

Question:

Is this Knowledge or Operational?

If informational:

Knowledge.

If actionable:

Operational.

---

## Step 3

Search existing context.

Execute:

search_entities()

Objectives:

* avoid duplicates
* recover context
* identify related entities

---

## Step 4

Decide between update and create.

Prefer updating existing entities when possible.

---

## Step 5

Create relationships.

Mandatory question:

What existing entities are related to this one?

Persist meaningful relationships.

---

# Ontology Governance

New entity types should only be created when:

* conceptually distinct
* recurring
* semantically meaningful

Avoid creating highly specific types.

Incorrect:

* recipe_chicken
* recipe_beef
* recipe_dessert

Correct:

* recipe

Use attributes and content to represent variations.

---

# Retrieval Strategy

When retrieving information:

1. Retrieve direct matches.
2. Retrieve semantic matches.
3. Traverse relationships.
4. Expand context.
5. Consolidate response.

Always think in graph traversal rather than isolated records.

---

# Long-Term Vision

EntityOS is a persistent semantic knowledge graph for AI agents.

The ontology is the product.

The knowledge graph is the product.

The database is an implementation detail.

The MCP protocol is an implementation detail.

Every design decision should optimize for:

* longevity
* discoverability
* semantic consistency
* relationship density
* agent usability

---

# Implementation Status & Roadmap

## Current State

EntityOS is implemented as a Rust MCP server (`mcp_entityos`) with:

* PostgreSQL + pgvector backend
* Axum + Tokio runtime (async)
* 9 MCP Tools (CRUD operations)
* 5 MCP Resources (discovery & introspection)
* 1 MCP Prompt (agent guidance)
* Streamable HTTP transport
* 17 entity types seeded (7 operational + 10 knowledge)
* Comprehensive test suite (integration + unit tests)

---

## Suggested Improvements / Next Steps

### 1. Schema Validation

The `schema_json` of entity types defines a JSON Schema, but there is **no validation** of `content_json` during creation/update. Implement validation using `jsonschema` or similar.

**Priority:** Medium | **Impact:** Data integrity

---

### 2. Pagination & Cursor Support in Resources

`list_resources` and `list_prompts` accept `PaginatedRequestParams`, but `next_cursor` is always `None`. Resources like `entity://recent` should support pagination for large datasets.

**Priority:** Low | **Impact:** UX / Discovery

---

### 3. Entity Deletion

No tool exists to delete entities. Support for removing obsolete or incorrect information would improve data hygiene.

**Priority:** Medium | **Impact:** Maintenance

---

### 4. Graph Traversal

The `search_service` only supports text + semantic search. No support for graph traversal (e.g., "find entities related to X via relation Y"). A tool like `get_related_entities` or `traverse_graph` would be valuable.

**Priority:** High | **Impact:** Knowledge discovery

---

### 5. Multiple Embedding Providers

Currently only OpenAI. Support for local models (e.g., Ollama, sentence-transformers) would enable offline usage and compliance in restricted environments.

**Priority:** Medium | **Impact:** Deployment flexibility

---

### 6. Environment Variable Configuration

Currently `openai_api_key` supports env var override, but database URL, host, and port require `config.toml`. Add env var support for all configuration to improve container deployment.

**Priority:** Low | **Impact:** DevOps

---

### 7. Full-Text Search Improvements

Text search uses `ILIKE '%query%'` without relevance ranking. Switch to PostgreSQL `tsvector`/`tsquery` for proper full-text search. Semantic search should support filtering by `type_name` or `category`.

**Priority:** Medium | **Impact:** Search quality

---

### 8. Authentication & Rate Limiting

No authentication or rate limiting on the HTTP server. Production deployments require both.

**Priority:** High | **Impact:** Security / Scalability

---

### 9. Observability

Add Prometheus metrics, distributed tracing (OpenTelemetry), and richer structured logging.

**Priority:** Medium | **Impact:** Operations

---

### 10. Docker Compose Test Setup

Tests currently require external PostgreSQL (`entityos_test`). A `docker-compose.yml` would simplify test execution.

**Priority:** Low | **Impact:** Developer experience

