# Feature Architecture: `tasks`

🌐 **[Open Interactive Diagram (Pele Playground)](https://pele.run/playground#source=classDiagram%0A++++direction+TB%0A%0A++++%25%25+%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%0A++++%25%25+%F0%9F%A7%A9+Feature+Slice%3A+tasks+%28with+1-hop+domain+neighbors%29%0A++++%25%25+%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%0A%0A++++class+AdrReadinessReport+%7B%0A++++++++%2Badr_id%3A+String%0A++++++++%2Bdiagnostics%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Binspected_files%3A+Vec%7EString%7E%0A++++++++%2Bis_valid%3A+bool%0A++++%7D%0A%0A++++class+DiagnosticFinding+%7B%0A++++++++%2Bcolumn_number%3A+Option%7Eusize%7E%0A++++++++%2Bfile_path%3A+String%0A++++++++%2Bfinding_type%3A+FindingType%0A++++++++%2Bline_number%3A+Option%7Eusize%7E%0A++++++++%2Bmessage%3A+String%0A++++++++%2Braw_context%3A+String%0A++++++++%2Bremediation_hint%3A+String%0A++++++++%2Btool_name%3A+String%0A++++%7D%0A%0A++++class+GlossaryDriftReport+%7B%0A++++++++%2Bavoid_violations%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Bdiagnostics%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Bis_valid%3A+bool%0A++++++++%2Borphan_models%3A+Vec%7EString%7E%0A++++++++%2Bphantom_terms%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+SpecReadinessReport+%7B%0A++++++++%2Bacceptance_criteria%3A+Vec%7EString%7E%0A++++++++%2Bdiagnostics%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Binspected_files%3A+Vec%7EString%7E%0A++++++++%2Bis_valid%3A+bool%0A++++++++%2Bmust_not_rules%3A+Vec%7EString%7E%0A++++++++%2Btask_id%3A+String%0A++++%7D%0A%0A++++class+TaskContract+%7B%0A++++++++%2Bacceptance_criteria%3A+Vec%7EString%7E%0A++++++++%2Btask_digest%3A+String%0A++++++++%2Btask_id%3A+String%0A++++++++%2Btask_title%3A+String%0A++++++++%2Bunresolved_criteria%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+TaskPackageInfo+%7B%0A++++++++%2Bacceptance_criteria%3A+Vec%7EString%7E%0A++++++++%2Bdomain%3A+Option%7EString%7E%0A++++++++%2Bfeature%3A+Option%7EString%7E%0A++++++++%2Bintent%3A+Option%7EString%7E%0A++++++++%2Bmetadata%3A+Option%7EOkfMetadata%7E%0A++++++++%2Bmust_not%3A+Vec%7EString%7E%0A++++++++%2Bpurpose%3A+String%0A++++++++%2Bscope%3A+Vec%7EString%7E%0A++++++++%2Bspec_ref%3A+Option%7EString%7E%0A++++++++%2Bstatus%3A+TaskStatus%0A++++++++%2Btask_id%3A+String%0A++++++++%2Btest_refs%3A+Vec%7EString%7E%0A++++++++%2Btitle%3A+String%0A++++++++%2Bunresolved_criteria%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+TaskStatus+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Active%0A++++++++Completed%0A++++++++Deprecated%0A++++++++Done%0A++++++++Draft%0A++++++++InProgress%0A++++++++Rejected%0A++++++++Reopened%0A++++++++Superseded%0A++++++++Todo%0A++++++++Unknown%0A++++++++Wip%0A++++%7D%0A%0A++++class+VerificationReport+%7B%0A++++++++%2Battestation%3A+Option%7EAttestationReport%7E%0A++++++++%2Bchecks%3A+Vec%7ECheckSummary%7E%0A++++++++%2Bdiagnostics%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Bexecution_metadata%3A+ExecutionMetadata%0A++++++++%2Bexecution_origin%3A+ExecutionOrigin%0A++++++++%2Blineage%3A+SessionLineageTrail%7E%0A++++++++%2Bproof_mode%3A+Option%7EString%7E%0A++++++++%2Bschema%3A+String%0A++++++++%2Bschema_version%3A+String%0A++++++++%2Btask_contract%3A+TaskContract%0A++++++++%2Btest_provenance%3A+TestProvenanceEvidence%7E%7E%0A++++++++%2Bverdict%3A+VerificationVerdict%0A++++++++%2Bworkspace_state%3A+WorkspaceState%0A++++%7D%0A%0A++++AdrReadinessReport+*--+DiagnosticFinding+%3A+diagnostics%0A++++GlossaryDriftReport+*--+DiagnosticFinding+%3A+avoid_violations%0A++++GlossaryDriftReport+*--+DiagnosticFinding+%3A+diagnostics%0A++++SpecReadinessReport+*--+DiagnosticFinding+%3A+diagnostics%0A++++TaskPackageInfo+*--+TaskStatus+%3A+status%0A++++VerificationReport+*--+DiagnosticFinding+%3A+diagnostics%0A++++VerificationReport+*--+TaskContract+%3A+task_contract)** • ← [Full Architecture](../../architecture.md) • 📋 [Feature Spec](../../specs/tasks.md)

> Scoped domænemodel for `tasks` (inkl. direkte 1-hop naborelationer). Åbn lokalt med pan/zoom via `xgauntlet topology open --feature tasks`.

```mermaid
classDiagram
    direction TB

    %% ====================================================================
    %% 🧩 Feature Slice: tasks (with 1-hop domain neighbors)
    %% ====================================================================

    class AdrReadinessReport {
        +adr_id: String
        +diagnostics: Vec~DiagnosticFinding~
        +inspected_files: Vec~String~
        +is_valid: bool
    }

    class DiagnosticFinding {
        +column_number: Option~usize~
        +file_path: String
        +finding_type: FindingType
        +line_number: Option~usize~
        +message: String
        +raw_context: String
        +remediation_hint: String
        +tool_name: String
    }

    class GlossaryDriftReport {
        +avoid_violations: Vec~DiagnosticFinding~
        +diagnostics: Vec~DiagnosticFinding~
        +is_valid: bool
        +orphan_models: Vec~String~
        +phantom_terms: Vec~String~
    }

    class SpecReadinessReport {
        +acceptance_criteria: Vec~String~
        +diagnostics: Vec~DiagnosticFinding~
        +inspected_files: Vec~String~
        +is_valid: bool
        +must_not_rules: Vec~String~
        +task_id: String
    }

    class TaskContract {
        +acceptance_criteria: Vec~String~
        +task_digest: String
        +task_id: String
        +task_title: String
        +unresolved_criteria: Vec~String~
    }

    class TaskPackageInfo {
        +acceptance_criteria: Vec~String~
        +domain: Option~String~
        +feature: Option~String~
        +intent: Option~String~
        +metadata: Option~OkfMetadata~
        +must_not: Vec~String~
        +purpose: String
        +scope: Vec~String~
        +spec_ref: Option~String~
        +status: TaskStatus
        +task_id: String
        +test_refs: Vec~String~
        +title: String
        +unresolved_criteria: Vec~String~
    }

    class TaskStatus {
        <<enumeration>>
        Active
        Completed
        Deprecated
        Done
        Draft
        InProgress
        Rejected
        Reopened
        Superseded
        Todo
        Unknown
        Wip
    }

    class VerificationReport {
        +attestation: Option~AttestationReport~
        +checks: Vec~CheckSummary~
        +diagnostics: Vec~DiagnosticFinding~
        +execution_metadata: ExecutionMetadata
        +execution_origin: ExecutionOrigin
        +lineage: SessionLineageTrail~
        +proof_mode: Option~String~
        +schema: String
        +schema_version: String
        +task_contract: TaskContract
        +test_provenance: TestProvenanceEvidence~~
        +verdict: VerificationVerdict
        +workspace_state: WorkspaceState
    }

    AdrReadinessReport *-- DiagnosticFinding : diagnostics
    GlossaryDriftReport *-- DiagnosticFinding : avoid_violations
    GlossaryDriftReport *-- DiagnosticFinding : diagnostics
    SpecReadinessReport *-- DiagnosticFinding : diagnostics
    TaskPackageInfo *-- TaskStatus : status
    VerificationReport *-- DiagnosticFinding : diagnostics
    VerificationReport *-- TaskContract : task_contract
```
