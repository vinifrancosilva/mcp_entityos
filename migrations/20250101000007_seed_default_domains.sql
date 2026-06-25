-- Seed default Domain entities (idempotent)
-- Define domains with rich metadata for agent context

DO $$
BEGIN
    -- ─── Projetos ───
    IF NOT EXISTS (SELECT 1 FROM entities e 
                   JOIN entity_types t ON e.type_id = t.id 
                   WHERE t.name = 'Domain' AND e.title = 'Projetos') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        SELECT t.id, 'Projetos',
            '{}'::jsonb,
            '{
                "description": "Gerenciamento de projetos e iniciativas",
                "icon": "🚀",
                "entity_types": ["project", "task", "milestone", "goal", "workflow"],
                "relation_types": ["belongs_to", "depends_on", "blocks", "implements", "supports"],
                "instructions": "Use este domínio para gerenciar projetos do início ao fim. Crie entidades do tipo project para cada iniciativa, task para atividades, milestone para checkpoints e goal para objetivos. Vincule tarefas a projetos com belongs_to e defina dependências com depends_on. Use blocks quando uma tarefa impede o progresso de outra."
            }'::jsonb
        FROM entity_types t WHERE t.name = 'Domain';
    END IF;

    -- ─── Notas ───
    IF NOT EXISTS (SELECT 1 FROM entities e 
                   JOIN entity_types t ON e.type_id = t.id 
                   WHERE t.name = 'Domain' AND e.title = 'Notas') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        SELECT t.id, 'Notas',
            '{}'::jsonb,
            '{
                "description": "Notas, ideias e conhecimento pessoal",
                "icon": "📝",
                "entity_types": ["note", "idea", "concept", "reference", "document", "research"],
                "relation_types": ["references", "related_to", "derived_from", "supports", "generated_from"],
                "instructions": "Use este domínio como um segundo cérebro. Capture notas rápidas (note), desenvolva ideias, conecte conceitos com related_to e referencie fontes com references. Organize pesquisas vinculando referências a notas. Use derived_from quando uma ideia evolui de um conceito anterior."
            }'::jsonb
        FROM entity_types t WHERE t.name = 'Domain';
    END IF;

    -- ─── Trading Journal ───
    IF NOT EXISTS (SELECT 1 FROM entities e 
                   JOIN entity_types t ON e.type_id = t.id 
                   WHERE t.name = 'Domain' AND e.title = 'Trading Journal') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        SELECT t.id, 'Trading Journal',
            '{}'::jsonb,
            '{
                "description": "Registro de operações, análises e aprendizados de trading",
                "icon": "📊",
                "entity_types": ["note", "concept", "reference", "goal", "task", "research"],
                "relation_types": ["references", "related_to", "derived_from", "generated_from", "depends_on"],
                "instructions": "Use este domínio para manter seu diário de trading. Registre setups como notes com tags (scalp, swing, position) no metadata. Documente aprendizados como concepts. Crie goals com metas de performance (win rate, R:R, drawdown). Vincule referências a materiais de estudo com references. Relacione operações semelhantes com related_to e derive aprendizados de setups com derived_from."
            }'::jsonb
        FROM entity_types t WHERE t.name = 'Domain';
    END IF;

    -- ─── Tarefas ───
    IF NOT EXISTS (SELECT 1 FROM entities e 
                   JOIN entity_types t ON e.type_id = t.id 
                   WHERE t.name = 'Domain' AND e.title = 'Tarefas') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        SELECT t.id, 'Tarefas',
            '{}'::jsonb,
            '{
                "description": "Gerenciamento de tarefas e atividades pendentes",
                "icon": "✅",
                "entity_types": ["task", "project", "reminder", "habit", "goal", "milestone"],
                "relation_types": ["belongs_to", "depends_on", "blocks", "references", "supports"],
                "instructions": "Use este domínio para organizar seu dia a dia. Crie tasks com prioridade (low/medium/high/critical) e prazo (due_date). Agrupe em projetos via belongs_to. Defina dependências com depends_on e bloqueios com blocks. Vincule hábitos e lembretes como reminders. Use milestones para marcar entregas importantes."
            }'::jsonb
        FROM entity_types t WHERE t.name = 'Domain';
    END IF;
END $$;
