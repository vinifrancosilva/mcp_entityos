INSERT INTO entity_types (id, name, category, description, schema_json)
VALUES (gen_random_uuid(), 'Domain', 'operational',
  'A Domain represents a logical entry point into the knowledge graph. It is a regular entity that the MCP protocol interprets as a graph navigation starting point.',
  '{"type": "object", "properties": {}}')
ON CONFLICT (name) DO NOTHING;
