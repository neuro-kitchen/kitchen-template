# JSON Schemas

Generated from the types of the documents that outlive their code (ARCHITECTURE.md, Contracts):
`session.schema.json` ({{px}}-session `Document`). A test fails when a committed schema differs
from the types; regenerate with `UPDATE_SCHEMAS=1 cargo xtask test -- committed_schema_is_current`
and commit the result.

The pipeline inside a session is kitchen's (`kitchen_contract::Pipeline`): its schema is
kitchen's, printed by `{{px}} pipeline --schema`.
