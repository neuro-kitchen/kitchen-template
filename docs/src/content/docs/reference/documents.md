---
title: Documents and schemas
description: The pipeline spec and the session document, their versions and JSON Schemas.
---

Two documents outlive the code that writes them, so both are versioned (`schema_version`) and
older files are migrated when they are opened:

| Document | Read by | Schema |
|---|---|---|
| Pipeline spec (`.toml`, `.json`) | `{{px}} run`, `{{px}}.pipeline`, the app, agents | [pipeline.schema.json](/{{project-name}}/schemas/pipeline.schema.json) |
| Session (`.json`) | the app, `{{px}} session`, agents (MCP) | [session.schema.json](/{{project-name}}/schemas/session.schema.json) |

`{{px}} spec --schema` prints the pipeline spec's schema for the version you have installed.
