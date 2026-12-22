# Living Feature Specification: `topology`

**Bounded Context**: `xGauntlet Core & Governance Engine` ([CONTEXT.md](../CONTEXT.md))  
**Feature Path**: `crates/xgauntlet-core/src/features/topology/`  
**Type**: `Stateless AST-Analysis & Diagramming Feature`  
**Governing ADRs**: [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md)

---

## 🎯 Purpose & Capability Boundary
The `topology` feature provides sub-5ms deterministic code topology analysis, AST symbol scanning, and Mermaid class diagram generation without background daemons:
- **Topology Scanner (`parser.rs`)**: Scans workspace source files, packages (`Cargo.toml`, `package.json`), and AST symbols (`fn`, `struct`, `enum`, `interface`) into a deterministic `TopologyGraph`.
- **Field & Relation Extractor (`parser.rs`)**: Scans struct fields and enum variants in domain model files (`models.rs`), resolving inter-model type dependencies (`Direct`, `Option<T>`, `Vec<T>`).
- **Mermaid Exporter (`mermaid.rs`)**: Exports the topology graph (or a single feature slice via `--feature <name>` with 1-hop domain neighbors) into a deterministic, syntax-compliant Mermaid `classDiagram` with sorted classes, fields, enum variants, and relationship arrows (`*--` composition / `..|>` realization).
- **Markdown & Pele Viewer (`markdown.rs`, `viewer.rs`)**: Renders GitHub/IDE-friendly Markdown wrappers (`architecture.md`, `docs/architecture/<feature>.md`) via content-comparing `write_if_changed` (skipping writes and preserving mtimes when content is unchanged) and a Zero-Daemon, self-contained HTML viewer powered by `obsidianmd/pele` (`xgauntlet topology open`) with pan/zoom, dark/light tokens, and offline raw-source fallback.
- **Visual Diagram**: [docs/architecture/topology.md](../docs/architecture/topology.md) • [Full Architecture](../architecture.md)
- **Blast Radius & Traversal (`traversal.rs`)**: Computes dependency shortest paths and topological impact analysis across components.
- **Agent Navigation & Queries (`find`, `outline`, path-resolved `blast-radius`)**: Uses path-unique module IDs, 1-indexed symbol line spans (`start_line`–`end_line` with short signatures), and resolved polyglot internal imports across Rust, TypeScript/JS, Python, Go, and Java to serve token-compact symbol lookups, file/directory outlines, and path/directory blast-radius queries. Read-only subcommands (`outline`, `find`, `blast-radius`, `path`, `inspect`, `ascii`, `neighbors`, `--help`) are permitted in `Task: NONE` (Read-Only) mode while mutating subcommands/flags (`export`, `open`, `scan`, `--out`, `-o`, `--output`, `--save`, `--write`) remain denied fail-closed (`4033`).

## 🚫 Invariants
- Must operate strictly under a sub-5ms cold start per file with zero external background daemons or language servers (Zero-Daemon Invariant).
- Must emit 100% deterministic, sorted Mermaid class diagram outputs (sorted nodes, fields, variants, and relationships) and only overwrite diagram/markdown files when rendered content actually changes (`write_if_changed`) to prevent non-reproducible git diffs.
- Must separate conceptual domain models from infrastructure boilerplate when `MermaidLevel::Conceptual` is requested.

## 📋 Relaterede Tasks
- [Task 021: AST Topology and Codebase Discovery Engine](../tasks/archive/021-ast-topology-and-codebase-discovery-engine.md)
- [Task 071: Domain AST Field & Relationship Extraction for Mermaid](../tasks/archive/071-domain-ast-mermaid-fields-and-relationships.md)
- [Task 074: Domain Relationship Completeness and Trait Realization](../tasks/archive/074-domain-relationship-completeness-and-trait-realization.md)
- [Task 075: Domain Orphan Resolution and AST Symbol Unification](../tasks/archive/075-domain-orphan-resolution-and-ast-symbol-unification.md)
- [Task 095: 1-Klik Mermaid DX, Feature-Scoped Diagrammer, Pele Viewer & HUD Links](../tasks/archive/095-mermaid-dx-markdown-scope-and-pele-viewer.md)
- [Task 112: Deterministisk Sortering & Write-If-Changed i Topology/Mermaid](../tasks/archive/112-deterministic-topology-mermaid-and-write-if-changed.md)
- [Task 131: Polyglot Topology Navigation (Path-Unique Graph, Line Spans, Find & Outline)](../tasks/archive/131-polyglot-topology-navigation-find-outline-and-blast-radius.md)
- [Task 132: Read-Only Topology Policy, Provenance Order & Verify --layer Fix](../tasks/archive/132-readonly-topology-provenance-order-and-verify-layer.md)
