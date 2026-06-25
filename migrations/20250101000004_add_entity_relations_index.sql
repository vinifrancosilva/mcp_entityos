-- Add indexes to entity_relations for better query performance
CREATE INDEX IF NOT EXISTS idx_entity_relations_source_type 
  ON entity_relations(source_entity_id, relation_type);

CREATE INDEX IF NOT EXISTS idx_entity_relations_target
  ON entity_relations(target_entity_id);
