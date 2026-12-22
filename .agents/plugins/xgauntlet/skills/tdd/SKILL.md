---
name: tdd
description: Streng Evidence-First Red-Green-Refactor test-drevet udvikling med lokale Git phase checkpoints, isolerede feature tests og forbud mod monolitiske testfiler (>1.000 linjer).
---

# Sovereign Skill: tdd

Fase 3 i xGauntlets Agentic SDLC: **Implementation via Test-Driven Development**.

`tdd` sikrer matematisk og empirisk beviselighed for al kode gennem den klassiske Red-Green-Refactor løkke koblet med lokale Git checkpoints.

---

## 🔄 TDD Faseløkken & Lokale Checkpoints

```text
SPEC (Human Gate) ➔ [RED ➔ GREEN ➔ REFACTOR (Autonomous Inner Loop)] ➔ GAUNTLET ➔ AUDIT (Human Gate)
```

### Autonomous TDD Inner Loop Princippet
Human-in-the-Loop gates tilhører opgavens ydre grænser:
1. **Gate 1: SPEC Godkendelse** – Mennesket godkender scope, kriterier og test-seams.
2. **Gate 2: AUDIT & HANDOFF Godkendelse** – Mennesket godkender review, evidens og endelig opgavelukning.

Den indre løkke `[RED ➔ GREEN ➔ REFACTOR]` er **100% autonom**:
Når en rød accepttest er skrevet og preflight-verificeret via `xgauntlet checkpoint --phase red`, må agenten **IKKE** standse op eller afvente brugergodkendelse. Agenten overgår umiddelbart til GREEN fasen i én sammenhængende eksekvering, da den mekaniske preflight og det atomiske Git-commit allerede garanterer sikkerhed og tilbagerulning.

### 1. SPEC Checkpoint
Når opgaven er godkendt af brugeren og valideret via `check-spec`, køres checkpoint med `BypassSandbox: true` (skriver til `.git/index.lock`):
```bash
xgauntlet checkpoint --phase spec
```

### 2. RED Fase (Skriv den fejlede accepttest først)
- Skriv nye accepttests i den dedikerede testfil defineret under `test_refs` (IKKE i en monolitisk test-god-fil).
- Kør lokalt checkpoint med `BypassSandbox: true` (preflight beviser automatisk RED-fejlen — undgå unødig ekstra manuel `cargo test`-kørsel lige før):
```bash
xgauntlet checkpoint --phase red
```
- **Autonom Overgang**: Fortsæt straks til GREEN fasen uden turn-pause!

### 3. GREEN Fase (Minimal implementation)
- Skriv den *minimale* mængde produktionskode, der får testen til at passere.
- Ved store filer (`>300` linjer) eller tværgående ændringer: orientér dig først med `xgauntlet topology outline <sti>`, `xgauntlet topology find <symbol>` og `xgauntlet topology blast-radius <sti-eller-mappe>` så du kun læser de nødvendige linjeintervaller.
- Hold dig strengt inden for opgavens deklarerede `scope: [...]`.
- Verificer at alle scoped tests passerer.
- Udfør lokalt checkpoint med `BypassSandbox: true` (validerer scope atomisk før `git add` og rapporterer shift-left `check-architecture`-advarsler):
```bash
xgauntlet checkpoint --phase green
```

### 4. REFACTOR & DONE Fase (Oprydning & Forsegling uden spild-loops)
- Refaktorer for læsbarhed, modularitet, typesikkerhed og fjernelse af duplikering.
- Overhold både `max_file_lines` (`<= 800` linjer) og `StructuralGodFileDetected`-grænserne (`production_sloc <= 400`, `fan-out <= 10`, `cohesion_clusters <= 3`).
- Kør `xgauntlet verify` (undgå redundant manuel `cargo clippy` / `xgauntlet check-spec` lige før `verify`, da de allerede er konfigurerede lag i `gauntlet.toml`), og afkryds `- [x]` i opgavefilen før `verify` — ellers fejler `verify` hurtigt som `[INCOMPLETE]` uden at køre lagene (tilsidesættes kun med `--allow-incomplete`).
- Udfør `REFACTOR`-checkpoint ved behov og afslut med `xgauntlet checkpoint --phase done` (`BypassSandbox: true`): **redigér IKKE `status: done` manuelt først** (`checkpoint --phase done` sætter selv `status: done` og printer handoff-kortet — kald ikke `xgauntlet handoff` bagefter).
- **Handoff-grænse ved mætning**: Hvis `Session` er `🔴 Saturated` eller `🚨 Critical`, må næste opgave IKKE påbegyndes i samme session. Afslut igangværende atomiske checkpoint og overdrag rent via `xgauntlet handoff` (mid-task pause) eller `xgauntlet checkpoint --phase done`.
```bash
xgauntlet checkpoint --phase refactor
```

---

## ⚡ Fast-Track Bugfix Lane (`intent: bug`)

For afgrænsede fejlrettelser understøttes et deterministisk 2-trins flow jf. [ADR 0011](docs/adr/0011-fast-track-worktree-inverse-proof-and-scoped-preflight.md):
- **Betingelser for Fast-Track**:
  1. Task intent er `bug` (`intent: bug` / `🐛 BUG FIX`).
  2. `scope` indeholder højst 3 konkrete kildefiler (`!scope.is_empty() && scope.len() <= 3`, ingen `*`/`**`-wildcards).
  3. Ingen berøring af `docs/adr/` eller `gauntlet.toml`.
- **2-trins Flow (`RED ➔ DONE`)**:
  1. `xgauntlet task new <slug> --intent bug --scope <file> --test <test_file>` (opretter `ACTIVE` bugfix-task i ét trin uden feature-spec ceremoni).
  2. Skriv regressionstest i `test_refs` og kør `xgauntlet checkpoint -p red` (kun `test_refs`, beviser fejlen mod baseline).
  3. Implementer rettelsen i `scope`.
  4. Kør `xgauntlet checkpoint -p done` (fuld verifikation og evidensforsegling med `proof_mode = "fast_track_red_to_done"`). Separat `SPEC`-, `GREEN`- og `REFACTOR`-commit er valgfrie.
- **Fail-Closed Provenance**: `checkpoint -p done` og `verify` afvises uden forudgående `RED`-commit.

---

## 🏗️ Konsolideret Test-Harness Mønster (Undgå Linker-Inflation)

I større Rust-workspaces fører snesevis af separate `[[test]]`-binarier til voldsomt linker-overhead. Anvend i stedet **modul-opdelte accepttests under én samlet harness**:
- Opret rod-harness i `tests/features.rs` (eller `tests/features_acceptance.rs`).
- Placer de enkelte feature-accepttests som moduler i `tests/features/<feature>_acceptance_test.rs`.
- Hver modulfil holdes skarpt afgrænset under 1.000 linjer jf. `max_test_file_lines`, men hele suiten kompileres og linkes som én samlet binærfil.
- Scoped preflight eksekverer målrettet via `cargo test --test features <submodule>`.

---

## 🧱 Black-Box Feature Module Indkapsling (Polyglot: Rust/Iced, TS/React, Java)

Under `GREEN` og `REFACTOR` overholdes de deterministiske grænse-gates i `xgauntlet check-architecture` (`app -> features -> core -> shared`, 0% intern mappestruktur-rigiditet indeni featuren, med auto-detektion af både 1-niveau `features/<feature>/` og 2-niveau `features/<subdomain>/<feature>/`):
- **Stateful UI-Feature (`features/<feature>/` eller `features/<domain>/<feature>/`):** Ejer sin egen tilstand (`State`), sine egne interne beskeder/events (`Message`) og eksponerer en eksplicit udgående `Action`/callback til `app`-orchestratoren. Importerer **aldrig** `crate::app::Message` eller global app-store baglæns.
- **Stateless Pipeline-Feature (`features/<feature>/` eller `features/<domain>/<feature>/`):** Ren funktionel transformation med eksplicit `Command`/`Input` og `Result`/`Output` over domænetyper fra `core` (`Shared Kernel`).
- **To-Trins `CONTEXT.md` Verifikation (`check-spec --context`):** Når nye offentlige domænemodeller (`pub struct` / `pub enum` i `models.rs`) introduceres under `GREEN`/`REFACTOR`, registreres de i `CONTEXT.md` (gerne som parentetiske model-aliaser under deres domænebegreb, f.eks. `**Architecture Gate (ArchitectureConfig / ArchitectureReport)**:`), så `xgauntlet check-spec --context` består i `GAUNTLET`-fasen.

### Polyglot Eksempler (Rust/Iced, TypeScript/React, Java)
- **Rust / Iced (`src/features/diagram/canvas/mod.rs`):**
  ```rust
  pub struct CanvasState { pub zoom: f32 }
  #[derive(Clone, Debug)]
  pub enum CanvasMessage { ZoomChanged(f32), NodeClicked(NodeId) }
  pub enum CanvasAction { None, InspectNode(NodeId) }
  pub fn update(state: &mut CanvasState, msg: CanvasMessage) -> CanvasAction { ... }
  ```
- **TypeScript / React (`src/features/diagram/canvas/CanvasFeature.tsx`):**
  ```tsx
  import type { DiagramNode } from '@/core/diagram';
  export interface CanvasFeatureProps {
    nodes: readonly DiagramNode[];
    onAction: (action: { type: 'INSPECT_NODE'; nodeId: string }) => void;
  }
  export function CanvasFeature({ nodes, onAction }: CanvasFeatureProps) { ... }
  ```
- **Java (`com.acme.features.billing.invoice.InvoiceFeature`):**
  ```java
  package com.acme.features.billing.invoice;
  import com.acme.core.money.Money;
  public final class InvoiceFeature {
      public record IssueInvoiceCommand(String customerId, Money total) {}
      public record InvoiceIssuedEvent(String invoiceId) {}
      public InvoiceIssuedEvent issue(IssueInvoiceCommand cmd) { ... }
  }
  ```

---

## 🚫 TDD Invarianter
- Skriv ALDRIG produktionskode før en fejlet test har påvist behovet (RED-first).
- Tilføj ALDRIG tests til monolitiske testfiler over 1.000 linjer.
- Foretag ALDRIG remote publication (`git push`) under TDD løkken.
- Foretag ALDRIG destruktive Git-kommandoer (`git reset --hard` eller `git clean -f`).
- Nye tests må ALDRIG fødes grønne. Hvis et nyt kriterie eller kant-case opdages under GREEN, skal testen bevises rød via en ny RED-cyklus eller verificeres via xGauntlets inverse preflight.
