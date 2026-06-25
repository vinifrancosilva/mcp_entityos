# EntityOS Feature Specification

# Domain-Scoped MCP Protocol

## Objective

Improve the usability of EntityOS by changing the **MCP interaction
protocol**, **without changing the graph model**.

The graph remains the only source of truth.

The only change is that LLMs no longer begin interacting directly with
the graph. They begin by selecting a **Domain**.

------------------------------------------------------------------------

# Core Principles

1.  Everything persistent is still an Entity.
2.  The graph remains universal.
3.  Domains are ordinary entities.
4.  Domains receive no special treatment from the database.
5.  The MCP protocol gives Domains a special meaning: they are entry
    points into the graph.
6.  All operations continue using the generic graph tools.

------------------------------------------------------------------------

# What is a Domain?

A Domain is simply another entity type.

Examples:

-   CRM
-   Projects
-   Recipes
-   Knowledge
-   Inventory
-   Journal

A Domain is **not**:

-   a database schema
-   a namespace
-   a container
-   a separate graph
-   an isolated application

It is simply a node in the graph.

Like every other entity, a Domain may:

-   have relationships;
-   contain metadata;
-   be searchable;
-   have embeddings;
-   be linked to any other entity.

There is nothing structurally different about it.

------------------------------------------------------------------------

# Architectural Change

The graph model DOES NOT change.

Current:

    EntityType
    Entity
    Relation
    Embedding

New:

    EntityType
    Entity
    Relation
    Embedding

Exactly the same.

The only evolution is the MCP protocol.

------------------------------------------------------------------------

# MCP Session

Every MCP session has a scope.

    scope = domain

or

    scope = graph

No additional scopes are required.

------------------------------------------------------------------------

# Session Initialization

When a client connects:

## Step 1

Search for entities of type:

    Domain

## Step 2

If Domains exist:

    scope = domain

Return:

-   current scope
-   available domains

Example:

``` json
{
  "scope": "domain",
  "available_domains": [
    "CRM",
    "Projects",
    "Recipes"
  ]
}
```

The LLM must choose one.

------------------------------------------------------------------------

## Step 3

If no Domains exist:

    scope = graph

Return:

``` json
{
  "scope": "graph",
  "reason": "No domains found.",
  "message": "Create a Domain or work directly on the graph."
}
```

This solves the bootstrap problem naturally.

------------------------------------------------------------------------

# Domain Selection

The LLM selects one Domain.

Example:

    Current scope:
    domain

    Current domain:
    CRM

From that point onward, every graph operation is interpreted relative to
the selected Domain.

The graph itself is not modified.

Only the current session context changes.

------------------------------------------------------------------------

# Important Concept

A Domain does **not** contain entities.

A Domain is simply the initial node from which the MCP begins graph
exploration.

The MCP does not treat Domains as containers.

It treats them as entry points.

This distinction is fundamental.

------------------------------------------------------------------------

# Graph Scope

When:

    scope = graph

the MCP exposes unrestricted graph access.

Capabilities include:

-   create/edit/delete Domains
-   ontology management
-   entity type management
-   unrestricted graph navigation
-   unrestricted graph CRUD

This replaces the previous idea of an "administrator mode".

Graph access is simply another scope.

------------------------------------------------------------------------

# Generic MCP Tools

The MCP continues exposing generic tools only.

Examples:

-   search_entities
-   get_entity
-   create_entity
-   update_entity
-   create_relation
-   remove_relation
-   search_graph

No domain-specific tools should ever exist.

For example, these should NOT exist:

-   crm.create_customer()
-   recipe.add_recipe()
-   project.create_task()

The protocol provides context.

The API remains generic.

------------------------------------------------------------------------

# Domain CRUD

Domains are managed exactly like any other entity.

The difference is that user interfaces may provide a dedicated CRUD
experience for Domain entities.

This is a UX decision, not a persistence decision.

------------------------------------------------------------------------

# Design Philosophy

The graph remains pure.

Domains are ordinary graph nodes.

The MCP protocol elevates Domains to become the preferred entry point
for LLM interactions.

The database does not know about "applications".

The graph does not know about "applications".

Only the MCP protocol interprets Domain entities as graph entry points.

This preserves the original EntityOS philosophy while making the
interaction model significantly more intuitive for AI agents.

------------------------------------------------------------------------

# Summary

EntityOS remains:

-   one graph;
-   one ontology;
-   one persistence model;
-   one generic API.

The only evolution is the interaction protocol:

LLM → MCP → Available Domains → Selected Domain → Graph Exploration

or, when no Domains exist:

LLM → MCP → Graph Scope → Create Domains or work directly on the graph.
