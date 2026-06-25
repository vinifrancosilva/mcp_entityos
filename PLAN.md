# EntityOS — MCP Server (Knowledge Operating System)

## Nome do Projeto

**mcp_entityos** — EntityOS MCP Server

## Resumo do que faz

EntityOS é um **Sistema Operacional de Conhecimento** para Agentes de IA, exposto como um **servidor MCP (Model Context Protocol)** via transporte **Streamable HTTP**. Ele fornece um grafo de conhecimento persistente onde:

- **Tudo é uma Entidade** — Não há tabelas específicas para domínios (tasks, notes, recipes, etc.). Todos os conceitos são representados através de *Entity Types* dinâmicos.
- **Relacionamentos são chave** — Entidades são ligadas por relações tipadas (belongs_to, references, depends_on, etc.) para formar um grafo semântico.
- **Busca semântica** — Usa embeddings da OpenAI (text-embedding-* via `pgvector`) para busca híbrida (texto + similaridade vetorial).
- **Evolução sem esquemas rígidos** — O sistema cresce através de novos tipos de entidade e novos relacionamentos, nunca através de novas tabelas no banco.

O servidor expõe **9 MCP Tools**, **5 MCP Resources** e **1 MCP Prompt** para que agentes de IA possam ler, criar, atualizar e buscar conhecimento de forma persistente entre sessões.

---

## Estrutura de Diretórios Principal

```
mcp_entityos/
├── Cargo.toml
├── Cargo.lock
├── config.toml.example         # Exemplo de configuração
├── Containerfile               # Docker multi-stage build (Rust 1.94 slim)
├── .gitignore
├── .dockerignore
├── AGENTS.md                   # Documentação completa da filosofia e arquitetura (828 linhas)
├── migrations/
│   ├── 20250101000001_core_tables.sql     # Tabelas: entity_types, entities, entity_relations
│   ├── 20250101000002_embeddings.sql      # Tabela: entity_embeddings (pgvector, 1536 dims)
│   └── 20250101000003_seed_types.sql      # Seed: 7 operational + 10 knowledge types
├── src/
│   ├── main.rs                 # Entrypoint: configuração, injeção de dependências, servidor Axum
│   ├── lib.rs                  # Declara módulos públicos
│   ├── config.rs               # Config TOML (database, server, mcp, openai)
│   ├── db.rs                   # Conexão PostgreSQL + migrations via SQLx
│   ├── mcp/
│   │   ├── mod.rs              # Implementação do ServerHandler (tools, resources, prompts)
│   │   ├── tools.rs            # Structs de parâmetros para as MCP Tools
│   │   ├── resources.rs        # Lógica dos 5 resources (ontology, types, schema, recent, graph)
│   │   └── prompts.rs          # Prompt "entityos_guide" com instruções para o agente
│   ├── models/
│   │   ├── mod.rs
│   │   ├── entity.rs           # Structs: Entity, CreateEntityParams, UpdateEntityParams, EntityWithRelations
│   │   ├── entity_type.rs      # Structs: EntityType, CreateEntityTypeParams, UpdateEntityTypeParams
│   │   └── entity_relation.rs  # Structs: EntityRelation, CreateRelationParams
│   ├── repositories/
│   │   ├── mod.rs
│   │   ├── entity_repository.rs    # CRUD entities + search_text + search_semantic + upsert_embedding
│   │   ├── relation_repository.rs  # CRUD entity_relations
│   │   └── type_repository.rs      # CRUD entity_types
│   └── services/
│       ├── mod.rs
│       ├── embedding_service.rs    # Geração de embeddings via OpenAI API
│       ├── entity_service.rs       # Lógica de negócio para entidades (create aciona embedding em background)
│       ├── relation_service.rs     # Validação e criação de relações
│       ├── search_service.rs       # Busca híbrida (texto ILIKE + semântica via pgvector)
│       └── type_service.rs         # Lógica de negócio para tipos (validação de categoria)
└── tests/
    ├── common/mod.rs               # Helpers de teste: pool, seed, limpeza serializada
    ├── entity_repository_test.rs
    ├── entity_service_test.rs
    ├── integration_flow_test.rs
    ├── mcp_tools_test.rs
    ├── relation_repository_test.rs
    ├── relation_service_test.rs
    ├── search_service_test.rs
    ├── type_repository_test.rs
    └── type_service_test.rs
```

---

## Dependências Principais (Cargo.toml)

| Dependência | Versão | Finalidade |
|---|---|---|
| **rmcp** | 1.7 | SDK MCP oficial Rust (server, macros, schemars, transport-streamable-http-server) |
| **tokio** | 1 (full) | Runtime assíncrono |
| **tokio-util** | 0.7 | CancellationToken para graceful shutdown |
| **axum** | 0.8 | Framework HTTP (transporte Streamable HTTP + rota /health) |
| **sqlx** | 0.9 | ORM reativo para PostgreSQL (runtime-tokio, uuid, chrono, migrate) |
| **pgvector** | 0.4 | Extensão de busca vetorial no PostgreSQL (com feature sqlx) |
| **async-openai** | 0.41 | Cliente da API OpenAI para geração de embeddings |
| **serde / serde_json** | 1 | Serialização/deserialização |
| **schemars** | 1 | Geração de JSON Schema para as tools MCP |
| **uuid** | 1 (v4, serde) | Geração e serialização de UUIDs |
| **chrono** | 0.4 (serde) | Timestamps com timezone |
| **toml** | 0.8 | Parsing do arquivo de configuração |
| **tracing / tracing-subscriber** | 0.1 / 0.3 | Logging estruturado com filtro por env var |
| **anyhow / thiserror** | 1 / 2 | Tratamento de erros |

---

## Funcionalidades / Endpoints Principais (MCP Server)

### MCP Tools (9)

| Tool | Descrição | Parâmetros Principais |
|---|---|---|
| `get_entity` | Recupera entidade por UUID (com relações e tipo) | `entity_id` |
| `search_entities` | Busca híbrida (texto + semântica) com filtros | `query`, `type_name?`, `category?`, `limit?` |
| `create_entity` | Cria nova entidade de um tipo (embedding em background) | `type_name`, `title`, `content?`, `metadata?` |
| `update_entity` | Atualiza content/metadata de uma entidade existente | `entity_id`, `content?`, `metadata?` |
| `upsert_entity` | Search + update ou create (evita duplicatas) | `type_name`, `title`, `content?`, `metadata?` |
| `create_relation` | Cria relação entre duas entidades | `source_entity_id`, `target_entity_id`, `relation_type` |
| `remove_relation` | Remove relação por ID | `relation_id` |
| `list_entity_types` | Lista todos os tipos de entidade disponíveis | (nenhum) |
| `create_entity_type` | Cria novo tipo com schema JSON | `name`, `category`, `description?`, `schema?` |
| `update_entity_type` | Atualiza descrição/schema de um tipo | `type_id`, `description?`, `schema?` |

### MCP Resources (5)

| URI | Descrição |
|---|---|
| `entity://ontology` | Ontologia completa: categorias, tipos, tipos de relação |
| `entity://types` | Todos os tipos de entidade com seus schemas |
| `entity://schema` | Schemas JSON de cada tipo de entidade |
| `entity://recent` | Últimas 20 entidades modificadas |
| `entity://graph` | Visão geral: contagem de tipos e entidades recentes |

### MCP Prompts (1)

| Nome | Descrição |
|---|---|
| `entityos_guide` | Instruções completas para agentes sobre como usar o EntityOS |

### Rotas HTTP

| Rota | Descrição |
|---|---|
| `POST /mcp` | Endpoint MCP Streamable HTTP |
| `GET /health` | Health check (retorna "ok") |

### Banco de Dados (PostgreSQL + pgvector)

- **Tabelas:** `entity_types`, `entities`, `entity_relations`, `entity_embeddings`
- **Seed inicial:** 7 tipos operacionais (task, project, goal, habit, reminder, workflow, milestone) + 10 tipos de conhecimento (note, recipe, book, article, concept, idea, document, meeting_note, research, reference) — todos com JSON Schema
- **Índices:** GIN trigram em `entities.title`, ivfflat em `entity_embeddings.embedding` (cosine distance)

### Tipos de Relação Suportados

`belongs_to`, `references`, `depends_on`, `supports`, `uses`, `related_to`, `generated_from`, `derived_from`, `blocks`, `implements`

---

## Sugestões de Melhoria / Próximos Passos

### 1. Schema Validation no Content
- O `schema_json` dos entity types define um JSON Schema, mas **não há validação** do `content_json` na criação/atualização. Implementar validação com `jsonschema` ou similar.

### 2. Paginação e Cursor em Resources
- `list_resources` e `list_prompts` já aceitam `PaginatedRequestParams`, mas o `next_cursor` é sempre `None`. Recursos como `entity://recent` poderiam suportar paginação.

### 3. Deleção de Entidades
- Não há tool para deletar entidades. Seria útil para remoção de informações obsoletas ou incorretas.

### 4. Busca por Relacionamentos (Graph Traversal) ✅ IMPLEMENTADO
- O `search_service` só busca por texto + semântica. Não há suporte a *graph traversal* (ex.: "encontre entidades relacionadas a X via relação Y"). ~~Uma tool `get_related_entities` ou `traverse_graph` seria valiosa.~~
- **Implementado:** Nova tool MCP `get_related_entities` com query recursiva CTE (`WITH RECURSIVE`), suporte a filtro por `direction` (outgoing/incoming/both), `relation_type`, profundidade configurável (`depth`) e `limit`. Inclui método no `RelationRepository` (`find_related_entities`), `RelationService` (`get_related_entities`), e modelo `RelatedEntity`.

### 5. Suporte a Múltiplos Provedores de Embedding
- Atualmente só OpenAI. Poderia suportar modelos locais (ex.: via Ollama, sentence-transformers) para permitir uso offline ou em ambientes restritos.

### 6. Configuração via Variáveis de Ambiente
- A `openai_api_key` já permite override via `OPENAI_API_KEY`, mas outras configs (database URL, host, port) só via `config.toml`. Adicionar suporte a env vars para facilitar deploy em containers.

### 7. Melhorias na Busca
- A busca textual usa `ILIKE '%query%'` sem ranking por relevância. Poderia usar `tsvector`/`tsquery` do PostgreSQL para full-text search. A busca semântica não tem filtro por `type_name` ou `category`.

### 8. Rate Limiting / Auth
- Não há autenticação ou rate limiting no servidor HTTP. Para uso em produção, seria importante adicionar.

### 9. Observabilidade
- Métricas Prometheus, tracing distribuído (OpenTelemetry) e logs estruturados mais ricos.

### 10. Testes de Integração com Container
- Os testes dependem de um PostgreSQL externo (`entityos_test`). Um `docker-compose.yml` ou `docker compose` test setup facilitaria a execução.
