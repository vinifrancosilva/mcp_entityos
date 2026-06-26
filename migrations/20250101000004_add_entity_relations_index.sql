-- Add indexes to entity_relations for better query performance.
--
-- Migration 01 already creates idx_entity_relations_target. Keep this
-- migration idempotent so databases that have migration 01 but not 04 can
-- still migrate forward without failing on the duplicate target index.
CREATE INDEX IF NOT EXISTS idx_entity_relations_source_type
  ON entity_relations(source_entity_id, relation_type);

CREATE INDEX IF NOT EXISTS idx_entity_relations_target
  ON entity_relations(target_entity_id);
