CREATE EXTENSION IF NOT EXISTS vector;

CREATE TABLE entity_embeddings (
    entity_id UUID PRIMARY KEY REFERENCES entities(id) ON DELETE CASCADE,
    embedding vector(1536)
);

CREATE INDEX idx_entity_embeddings_cosine
    ON entity_embeddings
    USING ivfflat (embedding vector_cosine_ops)
    WITH (lists = 100);
