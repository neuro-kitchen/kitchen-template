---
title: Documents and schemas
description: "The session document and kitchen's pipelines: their versions and JSON Schemas."
---

Two documents outlive the code that writes them, so both are versioned and older files are
migrated when they are opened:

| Document | Read by | Schema |
|---|---|---|
| Pipeline (`.json`, kitchen's format) | `{{px}} run`, `{{px}} pipeline`, `{{px}}.pipeline`, the app's Pipeline workspace, a server, agents | kitchen's: `{{px}} pipeline --schema` |
| Session (`.json`) | the app, `{{px}} session`, agents | [session.schema.json](/{{project-name}}/schemas/session.schema.json) |

A session holds its pipeline: the same format, so a pipeline made in the app runs headless with
`{{px}} run` and on a server unchanged.
