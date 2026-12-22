---
type: Task Package
title: "Task 131: Polyglot Topology Navigation (Path-Unique Graph, Line Spans, Find & Outline)"
description: "Opgradere xgauntlet topology på tværs af Rust, TypeScript/JS, Python, Go og Java med sti-unikke modul-ID'er, pålidelig import-opløsning, linjeintervaller på symboler, token-kompakte CLI-opslag (find, outline, blast-radius) samt kobling til xGauntlets agent-regler og skills."
status: done
intent: enhancement
feature: topology
spec_ref: "specs/topology.md"
generated: { by: process:antigravity-task-init, at: "2026-12-22T14:50:00Z" }
tags: [topology, ast, polyglot, navigation, find, outline, blast-radius, token-optimization, zero-daemon, adr-0001, adr-0013, adr-0015]
scope:
  - "tasks/131-polyglot-topology-navigation-find-outline-and-blast-radius.md"
  - "specs/topology.md"
  - "crates/xgauntlet-core/src/features/topology/**"
  - "crates/xgauntlet-core/src/lib.rs"
  - "crates/xgauntlet-cli/src/main.rs"
  - "crates/xgauntlet-cli/src/topology_commands.rs"
  - ".agents/plugins/xgauntlet/rules/AGENTS.md"
  - ".agents/plugins/xgauntlet/skills/tdd/SKILL.md"
  - ".agents/plugins/xgauntlet/skills/diagnose/SKILL.md"
  - ".agents/plugins/xgauntlet/skills/spec/SKILL.md"
  - "crates/xgauntlet-core/tests/topology_navigation_test.rs"
  - "crates/xgauntlet-core/tests/topology_engine_test.rs"
  - "crates/xgauntlet-core/tests/topology_mermaid_determinism_test.rs"
test_refs:
  - "crates/xgauntlet-core/tests/topology_navigation_test.rs"
---

# Task 131: Polyglot Topology Navigation (Path-Unique Graph, Line Spans, Find & Outline)

**Status**: `DONE`
**Intent**: `🔄 ENHANCEMENT`
**Oprettet**: `2026-12-22`

## 🎯 Formål

Opgradere `xgauntlet topology` fra primært at være en Mermaid-diagramgenerator til en hurtig, Zero-Daemon polyglot navigations- og indholdsfortegnelsesmotor for AI-agenter på tværs af **Rust, TypeScript/JS, Python, Go og Java**.

**Baggrund (empirisk måling på `kant`):**
- Nuværende scanner er allerede hurtig (**43 ms** for 282 Rust-filer / ~105.000 LOC), men **33 ud af 165 `src/`-filer forsvinder** pga. filnavne-kollisioner (`stem`-baserede ID'er som `kant::mod`, `kant::models`, `kant::state`, `kant::view`).
- **114 ud af 699 import-kanter** peger på ikke-eksisterende noder, så `blast-radius` på f.eks. `src/features/information_model` fejler eller returnerer kun 1 fil i stedet for de reelle 41 importerende `src/`-filer.
- Symbol-noder gemmer ikke linjeintervaller, så agenter ikke kan slå præcise spans op i store filer som `src/ui/app.rs` (7.753 linjer, 127 funktioner).
- Råt JSON-output fylder ~1,55 MB, og ingen af xGauntlets agent-regler eller skills beder agenter om at bruge `topology`.

**Afgrænsning:**
Målet er en lynhurtig, deterministisk "indholdsfortegnelse med sidetal og afhængighedsvejviser" — ikke at erstatte `rust-analyzer`/LSP for fuld type-tjekning, makroekspansion eller compiler-præcis call-graph.

## 📋 Acceptance Criteria

- [x] **AC1 (Sti-unikke modul-ID'er på alle 5 sprog)**: Rust, TypeScript/JS, Python, Go og Java bruger entydige, deterministiske modul-ID'er baseret på normaliseret relativ filsti (`/`), så filer med samme filnavn i forskellige mapper (`mod.rs`, `models.rs`, `state.rs`, `index.ts`, `__init__.py` m.fl.) aldrig overskriver hinanden.
- [x] **AC2 (Pålidelig polyglot import- og modul-opløsning)**: Interne `EdgeType::Imports`-kanter opløses til eksisterende mål-noder på tværs af alle 5 sprog (Rust `mod`, `use crate::...`, `use super::...`, `use self::...`, `{...}`-træer og `mod.rs`-mapper; TS/JS relative `./`/`../` og `index.*`; Python relative/pakke-imports og `__init__.py`; Go modul-imports mod `go.mod`; Java interne pakke-imports), med genbrug af principper/hjælpere fra `features/architecture/imports.rs` hvor relevant, så interne imports ikke ender som døde mål.
- [x] **AC3 (Linjeintervaller & signaturer på symboler)**: `TopologyNode` registrerer 1-indekseret `start_line` og `end_line` (samt kort signatur) for funktioner, metoder, structs, enums, traits, klasser og interfaces på tværs af alle 5 sprog (brace-matching for Rust/TS/Go/Java, indrykning for Python).
- [x] **AC4 (Token-kompakte CLI-kommandoer: `find`, `outline`, forbedret `blast-radius`)**:
  - `xgauntlet topology find <navn> [--workspace <dir>] [--json]`: Viser deterministisk alle matchende symboldefinitioner (`kind`, `navn`, `sti:start-end (N linjer)`) **samt** listen over interne filer, der importerer/refererer til symbolet eller dets ejer-modul.
  - `xgauntlet topology outline <sti-eller-mappe> [--workspace <dir>] [--json]`: Viser kompakt, linjesorteret indholdsfortegnelse over symboler med `start-end` linjeintervaller for en fil eller mappe/feature uden at dumpe fuld kildekode.
  - `xgauntlet topology blast-radius <mål> [--workspace <dir>] [--max-depth N] [--json]`: Accepterer både relativ filsti, mappesti (f.eks. `src/features/information_model`) og node-ID og returnerer alle berørte downstream-filer.
- [x] **AC5 (Kobling til xGauntlets agent-regler & skills)**: Opdatér `.agents/plugins/xgauntlet/rules/AGENTS.md` og `.agents/plugins/xgauntlet/skills/{tdd,diagnose,spec}/SKILL.md` med kort, konkret instruks om at bruge `xgauntlet topology outline`, `find` og `blast-radius` ved store filer (>300 linjer) og tværgående ændringer.
- [x] **AC6 (Modularitet, ADR 0015-grænser, Zero-Daemon & Verifikation)**: Split polyglot parsing og query-logik rent i nye moduler under `crates/xgauntlet-core/src/features/topology/` (hold hver produktionsfil inden for `max_file_lines <= 800`, `production_sloc <= 400`, `fan-out <= 10`, `cohesion_clusters <= 3`, inkl. refaktorering af `parser.rs` som pt. er 760 linjer); bevar eksisterende Mermaid-determinisme; bestå isolerede accepttests i `crates/xgauntlet-core/tests/topology_navigation_test.rs` samt fuld `cargo run -p xgauntlet-cli -- verify`.

## 🚫 Must NOT

- Må IKKE introducere baggrunds-dæmoner, eksterne language servers, eksterne parser-crates (`tree-sitter`/`syn`) eller LLM-kald under scanning eller opslag (Zero-Daemon + ADR 0015 zero-dependency).
- Må IKKE bryde eksisterende deterministisk Mermaid-eksport (`architecture.md` / `docs/architecture/*.md`) eller eksisterende `topology`-tests.
- Må IKKE overtræde `gauntlet.toml`-grænser (`max_file_lines = 800`, `max_test_file_lines = 1000`, `max_production_sloc = 400`).
- Standard tekstoutput fra `find`, `outline` og `blast-radius` må IKKE dumpe fulde kildefiler eller rå 1+ MB JSON.

## 🧭 Bevidste fravalg & mulige næste skridt (efter første test)

Denne sektion fastholder, hvad vi bevidst undlod i første iteration ud fra de tre afklaringsvalg — og hvornår de bør genovervejes efter empirisk afprøvning på `kant`:

1. **`find`-svarets format** *(valgt: definitioner med linjeintervaller + liste over filer der importerer/refererer til den)*
   - **Fravalgt nu:** Indlejrede kode-uddrag i svaret (f.eks. `--snippet`-flag) — undladt for at undgå, at store svar æder token-besparelsen ved flere matches. *Genovervej hvis:* praktiske tests viser, at AI'en bruger for mange ekstra runder på at åbne helt korte funktioner efter `find`.
   - **Fravalgt nu:** Ren definitions-tilstand uden brugerliste (f.eks. `--defs-only`) — kan tilføjes senere, hvis brugerlisten giver for meget støj på meget brugte symboler.
2. **Sprog & analysedybde** *(valgt: fuld opgradering af alle 5 sprog i én zero-dependency opgave)*
   - **Fravalgt nu:** Compiler-præcis semantisk call-graph via `rust-analyzer`/LSP, SCIP eller `rustdoc JSON` — undladt for at bevare Zero-Daemon og ensartet understøttelse på alle 5 sprog. *Genovervej hvis:* test på `kant` viser, at syntaktiske opslag misser vigtige sammenhænge i Rust (traits, `dyn Trait`, makroer), da `rust-analyzer` i så fald kan kobles på ved siden af som hybrid.
   - **Fravalgt nu:** `tree-sitter`/`syn`-parser eller lokal graf-database (SQLite/KuzuDB) — undladt pga. ADR 0015 (zero-dependency) og fordi direkte scanning allerede tager ~43 ms på `kant` uden forældet indeks. *Genovervej hvis:* meget store kodebaser gør direkte scanning mærkbart langsom.
3. **Kobling til AI-agenten** *(valgt: agent-regler i `AGENTS.md` + `tdd`/`diagnose`/`spec`-skills)*
   - **Fravalgt nu:** Automatisk injektion af berørte downstream-filer i Start-HUD / `PreInvocation` — undladt for at holde Start-HUD'en kompakt uden fast ekstra token-støj på hver besked. *Genovervej hvis:* test på `kant` viser, at agenter ofte glemmer at bruge `xgauntlet topology` af sig selv.
   - **Fravalgt nu:** MCP-server-indpakning af `topology` — undladt for at undgå fast MCP-værktøjs-overhead i hver chat; CLI-kald fylder 0 tokens, før de bruges.

## 🏛️ ADR-vurdering

Eksisterende [ADR 0001](../docs/adr/0001-package-by-feature-architecture.md), [ADR 0013](../docs/adr/0013-feature-architecture-boundaries-and-living-specs.md) og [ADR 0015](../docs/adr/0015-structural-god-file-detection-and-cohesion-gates.md) overholdes fuldt ud (zero-dependency, Zero-Daemon, Package-by-Feature og strukturelle grænser). Ingen ny ADR er påkrævet.

## 📝 Revisions

- 2026-12-22: Alle 6 AC implementeret og bevist grønne (`GREEN` checkpoint `c92bf7d`); `find`/`outline` CLI koblet direkte i `main.rs` for at undgå ændring af `checkers.rs` uden for deklareret scope.
- 2026-12-22: Dokumenteret bevidste fravalg og genovervejelses-triggere for `find`-format, analysedybde/sprog og agent-kobling.
- 2026-12-22: Oprettet opgavepakke efter empirisk analyse på Kant og afklaring af polyglot scope og CLI-kommandoer.

## 🧪 Verifikation

- `cargo run -p xgauntlet-cli -- check-spec -t 131`
- `cargo test -p xgauntlet-core --test topology_navigation_test --test topology_engine_test --test topology_mermaid_determinism_test`
- `cargo run -p xgauntlet-cli -- verify --task 131`
