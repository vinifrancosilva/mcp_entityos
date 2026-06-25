-- Seed GTD (Getting Things Done) domain with context entity type and default contexts
-- Implements the full GTD workflow: Capture → Process → Organize → Review → Engage

DO $$
DECLARE
    gtd_domain_id uuid;
    context_type_id uuid;
BEGIN
    -- ─────────────────────────────────────────────────────────────
    -- 1. Create 'context' entity type (for @casa, @trabalho, etc.)
    -- ─────────────────────────────────────────────────────────────
    IF NOT EXISTS (SELECT 1 FROM entity_types WHERE name = 'context') THEN
        INSERT INTO entity_types (id, name, category, description, schema_json)
        VALUES (
            gen_random_uuid(), 'context', 'operational',
            'An execution context for tasks, defining where or with what tool an action can be performed (e.g. @casa, @trabalho, @computador).',
            '{
                "type": "object",
                "properties": {
                    "prefix": {
                        "type": "string",
                        "description": "Context prefix (e.g. @casa, @trabalho)"
                    },
                    "description": {
                        "type": "string",
                        "description": "What this context means for task execution"
                    },
                    "icon": {
                        "type": "string",
                        "description": "Emoji representing the context"
                    }
                }
            }'::jsonb
        )
        RETURNING id INTO context_type_id;
    ELSE
        SELECT id INTO context_type_id FROM entity_types WHERE name = 'context';
    END IF;

    -- ─────────────────────────────────────────────────────────────
    -- 2. Create GTD Domain entity
    -- ─────────────────────────────────────────────────────────────
    IF NOT EXISTS (SELECT 1 FROM entities e 
                   JOIN entity_types t ON e.type_id = t.id 
                   WHERE t.name = 'Domain' AND e.title = 'GTD') THEN
        INSERT INTO entities (id, type_id, title, content_json, metadata_json)
        SELECT gen_random_uuid(), t.id, 'GTD',
            '{}'::jsonb,
            '{
                "description": "Fluxo completo do Getting Things Done: capturar, processar, organizar, revisar e executar",
                "icon": "🧠",
                "entity_types": ["task", "project", "note", "idea", "reference", "reminder", "habit", "context"],
                "relation_types": ["belongs_to", "depends_on", "blocks", "references", "related_to", "supports", "generated_from"],
                "instructions": "─── FLUXO GTD COMPLETO ───\n\n1. CAPTURAR: Tudo que chega vai pra Caixa de Entrada. Crie uma note ou task com metadata: {\"gtd_stage\": \"inbox\"}.\n\n2. PROCESSAR: Para cada item na inbox:\n   a) É acionável? NÃO → vira reference (consulta) ou idea (someday/maybe). SIM → próxima.\n   b) Próxima ação física? <2min → faça agora. >2min → crie task.\n   c) Múltiplas ações? Crie project com tasks via belongs_to.\n   d) Delegável? Task com metadata: {\"waiting_for\": \"nome\"}.\n\n3. ORGANIZAR:\n   - Próximas Ações: tasks sem project, status=pending\n   - Projetos: tasks vinculadas via belongs_to\n   - Aguardando: tasks com metadata.waiting_for\n   - Calendário: reminders com remind_at (apenas hard-date)\n   - Um dia/Talvez: ideas com metadata.someday=true\n   - Consulta: references com tags\n   - Contextos: tasks com metadata.context = \"@casa\", \"@trabalho\", etc.\n\n4. REVISAR:\n   - Semanal: revisar projects ativos, waiting_for, someday/maybe\n   - Criar habit \"Weekly Review\" com frequência weekly\n   - Garantir que toda task tem next_action clara\n\n5. EXECUTAR:\n   - Escolher por: contexto → energia → tempo → prioridade\n   - Filtrar tasks por metadata.context (@casa, @trabalho, @computador, @telefone, @qualquer)\n   - Vincular tasks a contextos via belongs_to"
            }'::jsonb
        FROM entity_types t 
        WHERE t.name = 'Domain'
        RETURNING id INTO gtd_domain_id;
    ELSE
        SELECT e.id INTO gtd_domain_id 
        FROM entities e 
        JOIN entity_types t ON e.type_id = t.id 
        WHERE t.name = 'Domain' AND e.title = 'GTD';
    END IF;

    -- ─────────────────────────────────────────────────────────────
    -- 3. Seed default contexts
    -- ─────────────────────────────────────────────────────────────
    IF NOT EXISTS (SELECT 1 FROM entities e
                   JOIN entity_types t ON e.type_id = t.id
                   WHERE t.name = 'context' AND e.title = '@casa') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        VALUES (context_type_id, '@casa',
            '{"prefix": "@casa"}',
            '{"description": "Tarefas que exigem estar em casa", "icon": "🏠", "prefix": "@casa"}'::jsonb);
    END IF;

    IF NOT EXISTS (SELECT 1 FROM entities e
                   JOIN entity_types t ON e.type_id = t.id
                   WHERE t.name = 'context' AND e.title = '@trabalho') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        VALUES (context_type_id, '@trabalho',
            '{"prefix": "@trabalho"}',
            '{"description": "Tarefas do ambiente profissional", "icon": "💼", "prefix": "@trabalho"}'::jsonb);
    END IF;

    IF NOT EXISTS (SELECT 1 FROM entities e
                   JOIN entity_types t ON e.type_id = t.id
                   WHERE t.name = 'context' AND e.title = '@computador') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        VALUES (context_type_id, '@computador',
            '{"prefix": "@computador"}',
            '{"description": "Tarefas que precisam de PC ou notebook", "icon": "💻", "prefix": "@computador"}'::jsonb);
    END IF;

    IF NOT EXISTS (SELECT 1 FROM entities e
                   JOIN entity_types t ON e.type_id = t.id
                   WHERE t.name = 'context' AND e.title = '@telefone') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        VALUES (context_type_id, '@telefone',
            '{"prefix": "@telefone"}',
            '{"description": "Ligações, mensagens e tarefas via celular", "icon": "📱", "prefix": "@telefone"}'::jsonb);
    END IF;

    IF NOT EXISTS (SELECT 1 FROM entities e
                   JOIN entity_types t ON e.type_id = t.id
                   WHERE t.name = 'context' AND e.title = '@qualquer') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        VALUES (context_type_id, '@qualquer',
            '{"prefix": "@qualquer"}',
            '{"description": "Pode ser feito em qualquer lugar", "icon": "🌍", "prefix": "@qualquer"}'::jsonb);
    END IF;

    IF NOT EXISTS (SELECT 1 FROM entities e
                   JOIN entity_types t ON e.type_id = t.id
                   WHERE t.name = 'context' AND e.title = '@recados') THEN
        INSERT INTO entities (type_id, title, content_json, metadata_json)
        VALUES (context_type_id, '@recados',
            '{"prefix": "@recados"}',
            '{"description": "Compras, banco, correios e tarefas de rua", "icon": "🛒", "prefix": "@recados"}'::jsonb);
    END IF;

    -- ─────────────────────────────────────────────────────────────
    -- 4. Link contexts to GTD domain via belongs_to
    -- ─────────────────────────────────────────────────────────────
    IF gtd_domain_id IS NOT NULL AND context_type_id IS NOT NULL THEN
        INSERT INTO entity_relations (source_entity_id, target_entity_id, relation_type)
        SELECT e.id, gtd_domain_id, 'belongs_to'
        FROM entities e
        WHERE e.type_id = context_type_id
          AND NOT EXISTS (
              SELECT 1 FROM entity_relations er
              WHERE er.source_entity_id = e.id 
                AND er.target_entity_id = gtd_domain_id 
                AND er.relation_type = 'belongs_to'
          );
    END IF;
END $$;
