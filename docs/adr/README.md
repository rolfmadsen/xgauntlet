---
type: Architecture Documentation Index
title: "Architecture Decision Records (ADRs)"
description: "Oversigt over projektets arkitekturbeslutninger og ADR-governance"
status: stable
generated: { by: process:xgauntlet-init, at: "2026-08-23T12:00:00Z" }
tags: [adr, architecture, index, okf]
---

# Architecture Decision Records (ADRs)

Dette katalog indeholder Architecture Decision Records (ADR) for `xGauntlet`.

- **Strict ADR Adherence**: AI-agenter og udviklere SKAL følge samtlige accepterede ADR'er i `docs/adr/`.
- **Active Sparring on Conflicts**: Hvis et forslag eller en prompt strider mod gældende ADR'er, SKAL agenten gøre opmærksom på konflikten og afklare beslutningen først.
- **Lazy Creation**: Nye ADR'er oprettes kun ved irreversible, ikke-trivielle arkitekturvalg.

## 📋 ADR Indeks

| ADR | Titel | Status | Kernebeslutning |
|---|---|---|---|
| [ADR 0001](0001-package-by-feature-architecture.md) | Package-by-Feature Architecture | `ACCEPTED` | Kildekode opdeles vertikalt i feature-slices under `crates/xgauntlet-core/src/features/`. |
| [ADR 0002](0002-cryptographic-evidence-authority.md) | Cryptographic Evidence Authority | `SUPERSEDED` | Erstattet af ADR 0005. Viser hvorfor lokale HMAC-nøgler fejler under samme OS-bruger. |
| [ADR 0003](0003-surgical-gatekeeper-and-no-remote-push.md) | Surgical Gatekeeper & No Remote Push | `ACCEPTED` | Fail-closed beskyttelse af kildekode uden aktiv task. Hård blokering af `git push`. |
| [ADR 0004](0004-harness-adapter-slices.md) | Vertical Slice Harness Adapters | `ACCEPTED` | Hver AI-harness (Antigravity, Claude Code, Codex) er en autonom vertikal slice. |
| [ADR 0005](0005-two-tier-verification-and-attestation-model.md) | Two-Tier Evidence and Trust Boundary | `ACCEPTED` | Lokal drift-kontrol (Tier 1) adskilles fra autoritativ Sigstore OIDC attestering i CI (Tier 2). |
| [ADR 0006](0006-multi-harness-policy-adapter-contract.md) | Multi-Harness Policy Adapter Contract | `ACCEPTED` | Strikt adskillelse af `CapabilityRequest` og `EnforcementContext`. Zero cryptographic authority. |
| [ADR 0007](0007-local-transparent-supervisor-and-wasm-verifier.md) | Zero-Daemon WASM Policy Verifier | `ACCEPTED` | Nul ambient authority via in-memory Wasmtime og matematisk pre/post manifestkontrol. |
| [ADR 0008](0008-sovereign-agentic-sdlc-task-scoping-and-design-tokens.md) | Sovereign Agentic SDLC & Task Scoping | `ACCEPTED` | 7-faset SDLC, suveræn skill suite, obligatorisk task scoping og tilgængelige design tokens. |
| [ADR 0009](0009-autonomous-tdd-inner-loop-and-boundary-human-gates.md) | Autonomous TDD Inner Loop & Boundary Human Gates | `ACCEPTED` | Autonom overgang mellem RED og GREEN ved mekanisk verificeret test; bevarelse af menneskelige grænse-gates. |
| [ADR 0010](0010-adr-bound-architectural-exemptions-and-monotonic-ratchets.md) | ADR-Bound Architectural Exemptions & Monotonic Ratchet Governance | `ACCEPTED` | Obligatorisk ADR-tilknytning for alle undtagelser; forbud mod autonom forøgelse af ratchet-lofter. |
| [ADR 0011](0011-fast-track-worktree-inverse-proof-and-scoped-preflight.md) | Fast-Track Bugfix Protocol, Worktree Inverse Proof, and Scoped Preflight Execution | `ACCEPTED` | Scoped test eksekvering under TDD; Fast-Track 2-trins flow og isoleret worktree invers bevis for fejlrettelser. |
| [ADR 0012](0012-vertical-slice-boundaries-and-adr-lifecycle.md) | Deterministic Vertical Slice Boundary Gates, Living Slice Specifications, and ADR Lifecycle | `SUPERSEDED` | Erstattet af ADR 0013. Videreførte 4-lags arkitektur-gates, `specs/` og ADR-livscyklus med `Feature`-terminologi. |
| [ADR 0013](0013-feature-architecture-boundaries-and-living-specs.md) | Feature Architecture Boundaries, Living Feature Specifications, and ADR Lifecycle | `ACCEPTED` | Erstatter `Vertical Slice`-terminologi med `Feature` (`feature_root`, `isolate_features`, `spec_ref`) med fuld legacy-kompatibilitet for `slice`. |
| [ADR 0014](0014-worktree-isolated-multi-agent-and-subagent-supervision.md) | Worktree-Isolated Multi-Agent & Subagent Supervision | `ACCEPTED` | Enkelt-skriver pr. git worktree, kanonisk delegation-klassifikation på tværs af harnesses, worktree-lokal task-binding og sessions-scopet telemetri. |
| [ADR 0015](0015-structural-god-file-detection-and-cohesion-gates.md) | Deterministic Structural God-File Detection and Cohesion Gates | `ACCEPTED` | Zero-dependency polyglot komposit god-file-gate (produktions-SLOC, intern fan-out, LCOM4-klynger) med eksplicitte ADR-ratchets. |

