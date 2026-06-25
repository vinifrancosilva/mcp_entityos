-- Add tsvector column and GIN index for full-text search (Portuguese)
ALTER TABLE entities ADD COLUMN IF NOT EXISTS search_vec tsvector;

-- Populate from existing data (title weighted more heavily)
UPDATE entities SET search_vec = 
  setweight(to_tsvector('portuguese', coalesce(title, '')), 'A') ||
  setweight(to_tsvector('portuguese', coalesce(content_json::text, '')), 'B')
WHERE search_vec IS NULL;

CREATE INDEX IF NOT EXISTS idx_entities_search_vec ON entities USING GIN (search_vec);

-- Trigger to keep search_vec updated on INSERT or UPDATE
CREATE OR REPLACE FUNCTION entities_search_update() RETURNS trigger AS $$
BEGIN
  NEW.search_vec := 
    setweight(to_tsvector('portuguese', coalesce(NEW.title, '')), 'A') ||
    setweight(to_tsvector('portuguese', coalesce(NEW.content_json::text, '')), 'B');
  RETURN NEW;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_entities_search_vec ON entities;
CREATE TRIGGER trg_entities_search_vec
  BEFORE INSERT OR UPDATE ON entities
  FOR EACH ROW EXECUTE FUNCTION entities_search_update();
