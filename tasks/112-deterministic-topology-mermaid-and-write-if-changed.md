---
type: Task Package
title: "Task 112: Deterministisk Sortering & Write-If-Changed i Topology/Mermaid"
description: "Sortér Mermaid-relationer og AST-afledte felter deterministisk (BTreeSet/BTreeMap) i topology-generatoren og skriv kun architecture.mermaid, architecture.md og docs/architecture/*.md til disk ved reelle indholdsændringer."
status: done
intent: bug
feature: topology
spec_ref: "specs/topology.md"
generated: { by: process:antigravity-task-init, at: "2026-11-28T16:45:00Z" }
tags: [topology, mermaid, determinism, dx]
scope:
  - "tasks/112-deterministic-topology-mermaid-and-write-if-changed.md"
  - "crates/xgauntlet-core/src/features/topology/mermaid.rs"
  - "crates/xgauntlet-core/src/features/topology/markdown.rs"
  - "crates/xgauntlet-core/src/features/topology/parser.rs"
  - "specs/topology.md"
test_refs:
  - "crates/xgauntlet-core/tests/topology_mermaid_determinism_test.rs"
---

# Task 112: Deterministisk Sortering & Write-If-Changed i Topology/Mermaid

**Status**: `DONE`
**Intent**: `🐛 BUG FIX`
**Oprettet**: `2026-11-28`

---

## 🎯 Formål

Eliminér tilfældig rækkefølge i autogenererede arkitekturdiagrammer (`architecture.mermaid`, `architecture.md`, `docs/architecture/*.md`) og falsk dirty git-status efter `xgauntlet checkpoint` og `xgauntlet verify`:
1. Opsaml alle Mermaid-relationer i `rendered_edges: BTreeSet<String>` før de skrives ud i `crates/xgauntlet-core/src/features/topology/mermaid.rs`, og sikr deterministisk sortering af noder/felter/edges i `parser.rs`.
2. Indfør `write_if_changed`-hjælper i `crates/xgauntlet-core/src/features/topology/markdown.rs` (`sync_workspace_diagrams`), så diagram- og markdownfiler kun skrives til disk, når det renderede indhold reelt afviger fra den eksisterende fil.

---

## 📋 Acceptance Criteria

- [x] **AC1 (Deterministisk Mermaid-output):** Gentagne kald til `export_mermaid_class_diagram` og `export_feature_mermaid_class_diagram` på identiske eller omarrangerede `graph.edges`/`HashMap`-inputs producerer byte-for-byte identisk output med sorterede noder, felter og relationer.
- [x] **AC2 (Write-if-changed i `sync_workspace_diagrams`):** `architecture.mermaid`, `architecture.md` og `docs/architecture/*.md` overskrives kun, hvis filen ikke findes eller dens indhold afviger fra det nyrenderede indhold (bevarer mtime og undgår støj i git/fs).
- [x] **AC3 (Regressionstests):** Dedikerede tests beviser deterministisk relation-rækkefølge og uændrede fil-mtimes ved gentagen synkronisering uden kodeændringer.

---

## 🚫 Must NOT

- Må **IKKE** ændre den semantiske Mermaid-syntaks eller bryde Pele Playground-kompatibilitet.
- Må **IKKE** foretage remote publication (`git push`) eller destruktive git-kommandoer jf. ADR 0003.

---

## 📝 Revisions

- 2026-11-28: Oprettet draft-opgavepakke for deterministisk topology/Mermaid-eksport og write-if-changed.
- 2026-11-28: Aktiveret opgavepakke efter Gate 1-godkendelse (alfabetisk sortering af noder, felter, varianter og relationer).
- 2026-11-28: Implementeret deterministisk sortering i `mermaid.rs` og `parser.rs`, tilføjet `write_if_changed` i `markdown.rs`, opdateret `specs/topology.md` og bestået regressionstests (`topology_mermaid_determinism_test`).
- 2026-11-28: Gate 2 godkendt; verificeret og forseglet som DONE.

---

## 🧪 Verifikation

- `cargo test -p xgauntlet-core --test topology_mermaid_determinism_test`
- `cargo run -p xgauntlet-cli -- verify --task 112 --save`
