## What and why

<!-- What this changes and why; link the issue it closes (Closes #…). -->

## Checks

- [ ] `cargo xtask check-layers`: every crate in its layer (kitchen.toml)
{%- if gpu %}
- [ ] `cargo xtask test`: the one build, on the runtimes listed here: <!-- wgpu / CUDA / CPU; CI runs the CPU runtime only -->
{%- else %}
- [ ] `cargo xtask test`: the one build
{%- endif %}
- [ ] Python tests, if the bindings or the operations they call changed: `maturin develop --profile validate`, then `pytest bindings/python/tests`
- [ ] Results checked against their reference where they can change
- [ ] Session document or pipeline spec changed: `SCHEMA_VERSION` bumped and a migration added (`engine/{{px}}-session/src/migrate.rs`)
- [ ] Docs and the CHANGELOG updated if behaviour or API changed

## Licences

- [ ] No MIT / Apache-licensed crate gains a dependency on a crate under another licence (kitchen.toml `[rules] isolated`); code ported from elsewhere keeps its upstream notice (see CONTRIBUTING.md)
