# Feature Architecture: `architecture`

🌐 **[Open Interactive Diagram (Pele Playground)](https://pele.run/playground#source=classDiagram%0A++++direction+TB%0A%0A++++%25%25+%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%0A++++%25%25+%F0%9F%A7%A9+Feature+Slice%3A+architecture+%28with+1-hop+domain+neighbors%29%0A++++%25%25+%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%0A%0A++++class+ArchitectureFinding+%7B%0A++++++++%2Bcategory%3A+ArchitectureFindingCategory%0A++++++++%2Bfile_path%3A+String%0A++++++++%2Bline_number%3A+Option%7Eusize%7E%0A++++++++%2Bmessage%3A+String%0A++++++++%2Bremediation_hint%3A+String%0A++++%7D%0A%0A++++class+ArchitectureFindingCategory+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++ExemptionAdrNotAccepted%0A++++++++ExemptionAdrNotFound%0A++++++++ExemptionCeilingExceeded%0A++++++++ExemptionMissingAdr%0A++++++++FileExceedsMaxLines%0A++++++++ForbiddenImportDetected%0A++++++++ForbiddenTokenDetected%0A++++++++RatchetBaselineUnreadable%0A++++++++RatchetCeilingInflated%0A++++++++StructuralGodFileDetected%0A++++++++TestFileExceedsMaxLines%0A++++%7D%0A%0A++++class+ArchitectureReport+%7B%0A++++++++%2Bfiles_scanned%3A+usize%0A++++++++%2Bfindings%3A+Vec%7EArchitectureFinding%7E%0A++++++++%2Bis_valid%3A+bool%0A++++++++%2Bnotices%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+CohesionCluster+%7B%0A++++++++%2Bsymbols%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+StructuralMetrics+%7B%0A++++++++%2Bcohesion_clusters%3A+Vec%7ECohesionCluster%7E%0A++++++++%2Binternal_imports%3A+Vec%7EString%7E%0A++++++++%2Bproduction_sloc%3A+usize%0A++++%7D%0A%0A++++ArchitectureFinding+*--+ArchitectureFindingCategory+%3A+category%0A++++ArchitectureReport+*--+ArchitectureFinding+%3A+findings%0A++++StructuralMetrics+*--+CohesionCluster+%3A+cohesion_clusters)** • ← [Full Architecture](../../architecture.md) • 📋 [Feature Spec](../../specs/architecture.md)

> Scoped domænemodel for `architecture` (inkl. direkte 1-hop naborelationer). Åbn lokalt med pan/zoom via `xgauntlet topology open --feature architecture`.

```mermaid
classDiagram
    direction TB

    %% ====================================================================
    %% 🧩 Feature Slice: architecture (with 1-hop domain neighbors)
    %% ====================================================================

    class ArchitectureFinding {
        +category: ArchitectureFindingCategory
        +file_path: String
        +line_number: Option~usize~
        +message: String
        +remediation_hint: String
    }

    class ArchitectureFindingCategory {
        <<enumeration>>
        ExemptionAdrNotAccepted
        ExemptionAdrNotFound
        ExemptionCeilingExceeded
        ExemptionMissingAdr
        FileExceedsMaxLines
        ForbiddenImportDetected
        ForbiddenTokenDetected
        RatchetBaselineUnreadable
        RatchetCeilingInflated
        StructuralGodFileDetected
        TestFileExceedsMaxLines
    }

    class ArchitectureReport {
        +files_scanned: usize
        +findings: Vec~ArchitectureFinding~
        +is_valid: bool
        +notices: Vec~String~
    }

    class CohesionCluster {
        +symbols: Vec~String~
    }

    class StructuralMetrics {
        +cohesion_clusters: Vec~CohesionCluster~
        +internal_imports: Vec~String~
        +production_sloc: usize
    }

    ArchitectureFinding *-- ArchitectureFindingCategory : category
    ArchitectureReport *-- ArchitectureFinding : findings
    StructuralMetrics *-- CohesionCluster : cohesion_clusters
```
