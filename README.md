# Deterministic Finite State Machine (DFSM)

A tiny Rust library + tools for building and running **DFSMs over bytes** and for
**bulk-testing** them from a single TOML file. Includes a renderer that turns
each DFSM case into a Graphviz diagram.

## Features

- **One source of truth**: DFSM implementation lives in `src/lib.rs`.
- **Bulk tests from TOML**: define DFSMs + inputs + expected results in `cases/cases.toml`.
- **Diagram renderer**: generate Graphviz **DOT** and optionally **SVG** diagrams per case.

## Testing

```
cargo run --bin run_cases -- cases/cases.toml
```

## Rendering diagrams

The renderer always emits DOT files, and will also render SVG if Graphviz is available.

```
# DOT + SVG (default path/format)
cargo run --bin render_diagrams

# Explicit input / output directory / format
cargo run --bin render_diagrams -- cases/cases.toml --out diagrams --format svg
cargo run --bin render_diagrams -- cases/cases.toml --out diagrams --format dot