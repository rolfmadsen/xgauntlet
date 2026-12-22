pub mod features;

pub use features::adapters::{
    clean_stdin, format_post_tool_use_payload, format_post_tool_use_payload_with_directive,
    get_adapter, merge_post_tool_use_hook, wrap_response_with_hud, AdapterHookVerdict,
    AdapterValidationResult, AntigravityAdapter, ClaudeCodeAdapter, CodexAdapter, HarnessAdapter,
    HarnessKind, MistralAdapter, NormalizedToolCall, ValidationIssue, ValidationSeverity,
    SUPPORTED_HARNESSES,
};
pub use features::architecture::{
    analyze_file_structure, run_architecture_check, ArchitectureConfig, ArchitectureExemption,
    ArchitectureFinding, ArchitectureFindingCategory, ArchitectureReport, CohesionCluster,
    StructuralMetrics,
};
pub use features::checkpoint::{
    compose_commit_message, execute_git_commit, extract_short_task_id, run_checkpoint,
    run_preflight_check, stage_workspace_changes, CheckpointError, CheckpointOptions,
    CheckpointPhase, CheckpointResult, SessionHandoff,
};
pub use features::config::{
    default_config_for_stack, default_config_for_stack_and_workspace, detect_composite_typescript,
    detect_stack, get_stack_profile, is_composite_typescript_tsconfig, list_supported_stacks,
    load_config, validate_config, ConfigValidationIssue, ConfigValidationReport, PathsConfig,
    StackProfile,
};
pub use features::diagnostics::{
    extract_cargo_check_findings, extract_cargo_mutants_findings, extract_cargo_test_findings,
    extract_clippy_findings, extract_eslint_findings, extract_hypothesis_findings,
    extract_mutants_py_findings, extract_proptest_findings, extract_pytest_findings,
    extract_ruff_findings, extract_tsc_findings, extract_vitest_findings, DiagnosticFinding,
    DiagnosticParser, DiagnosticReport, FindingType,
};
pub use features::doctor::{
    run_doctor, DoctorCategory, DoctorCheckItem, DoctorCheckStatus, DoctorError, DoctorOptions,
    DoctorReport, DoctorVerdict,
};
pub use features::evidence::{
    classify_evidence_payload, compute_digest_of_files, compute_file_git_blob_oid,
    compute_file_raw_hash, compute_workspace_manifest, current_iso_utc, generate_report_json,
    generate_report_markdown, is_binary_buffer, is_excluded, load_report_json,
    load_verification_report, save_verification_report, verify_attestation_file,
    verify_self_mutation, verify_workspace_state_match, AttestationError, AttestationReport,
    AttestationStatus, CanonicalWorkspaceManifest, CheckStatus, CheckSummary, DriftViolation,
    ExecutionMetadata, ExecutionOrigin, LineageError, ManifestError, ManifestItem, ReportError,
    SelfMutationViolation, SessionLineageEntry, SessionLineageTrail, TaskContractSummary,
    TrustDecision, TrustPolicy, VcsMetadata, VerificationReport, VerificationVerdict,
    WorkspaceState, DEFAULT_SCOPES, EXCLUDED_DIRS, EXCLUDED_FILES, GENESIS_DIGEST,
};
pub use features::gauntlet::{
    execute_gauntlet_pipeline, execute_layer, run_gauntlet, ConfigError, GauntletConfig,
    GauntletExecutionOutcome, GauntletOptions, GauntletPipelineError, GauntletReport, LayerConfig,
    LayerDefinition, LayerExecutionStatus, LayerRequirement, LayerResult,
};
pub use features::migration::{
    run_migration, MigrationError, MigrationItem, MigrationOptions, MigrationReport,
};
pub use features::plugin::{
    discover_harnesses_in, discover_installed_harnesses, get_embedded_hooks_manifest,
    get_embedded_plugin_manifest, get_embedded_rules_agents_md, get_embedded_skill,
    list_embedded_skills, run_plugin_install, DiscoveredHarness, PlatformTarget, PluginError,
    PluginInstallOptions, PluginInstallReport, PluginInstallStatus, PluginTargetInstallReport,
    ALL_EMBEDDED_SKILLS,
};
pub use features::policy::{
    has_path_traversal, is_harness_whitelisted_path, is_harness_whitelisted_path_with_homes,
    is_session_brain_artifact_path, is_session_brain_artifact_path_with_homes, CapabilityRequest,
    DecisionVerdict, EnforcementContext, PathSecurityError, PolicyDecision, PolicyError,
    PolicyEvaluator, ToolActionType, WasmPolicyEngine, WorkspaceRelativePath,
};
pub use features::release::{
    bump_semver, check_adr_coverage, check_release_readiness, collect_release_backup_candidates,
    extract_declared_versions, generate_release_git_instructions,
    generate_release_git_instructions_with_files, parse_changelog_versions,
    prepare_changelog_release, stage_done_tasks_for_release, update_manifest_versions,
    validate_changelog, AdrCoverageSummary, ManifestVersionSummary, ReleaseArchiveStaging,
    ReleaseError, ReleaseFinding, ReleaseFindingCategory, ReleaseReadinessEngine,
    ReleaseReadinessOptions, ReleaseReadinessReport, SemverBump,
};
pub use features::scaffold::{
    generate_templates, generate_templates_for_workspace,
    generate_templates_for_workspace_with_options, run_scaffold, ScaffoldAction, ScaffoldError,
    ScaffoldFileReport, ScaffoldOptions, ScaffoldResult, ScaffoldTemplate,
};
pub use features::tasks::{
    check_adr_frontmatter, check_all_adrs, check_all_tasks, check_task_specification,
    collect_git_telemetry, collect_task_files, extract_task_number, has_active_task,
    inspect_task_telemetry, is_task_active, list_workspace_tasks, parse_criteria_progress,
    parse_frontmatter, parse_task_content, parse_task_file, parse_task_status,
    resolve_active_task_id, resolve_active_task_path, resolve_latest_done_task_id,
    resolve_latest_done_task_path, resolve_task_contract, resolve_task_file_path,
    validate_context_content, validate_context_glossary, validate_glossary_drift,
    validate_iso_timestamp, Actor, AdrReadinessReport, CriteriaProgress, GeneratedEntry,
    GitTelemetry, GlossaryDriftOptions, GlossaryDriftReport, OkfError, OkfMetadata,
    ScaffoldTaskOptions, SourceEntry, SpecReadinessReport, TaskArchiveEntry, TaskArchiveOptions,
    TaskArchiveResult, TaskContract, TaskError, TaskPackageInfo, TaskScaffoldResult,
    TaskScaffolder, TaskStatus, TaskSummaryItem, TaskTelemetry, VerifiedEntry,
};
pub use features::telemetry::{
    get_phase_directive, render_jit_directive, JitPhaseDirective, PipelinePhase,
};
pub use features::topology::{
    build_outline, calculate_blast_radius, discover_topology_features,
    export_feature_mermaid_class_diagram, export_mermaid_class_diagram, find_neighbors,
    find_shortest_path, find_symbols, load_topology, open_in_browser, render_architecture_markdown,
    render_ascii_topology, render_feature_architecture_markdown, render_find_report,
    render_outline_report, render_pele_viewer_html, resolve_target_nodes, save_topology,
    scan_workspace, scan_workspace_topology, write_pele_viewer_html, BlastRadiusReport, Direction,
    EdgeType, FileOutline, FindSymbolReport, MermaidExportOptions, MermaidLevel, NodeType,
    OutlineEntry, OutlineReport, SymbolMatch, TopologyEdge, TopologyError, TopologyGraph,
    TopologyNode, TopologyOptions, TOPOLOGY_FILE_PATH,
};
pub use features::wasm::{WasmError, WasmRuntimeHost};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineInfo {
    pub name: &'static str,
    pub version: &'static str,
}

pub fn get_engine_info() -> EngineInfo {
    EngineInfo {
        name: "xgauntlet-core",
        version: VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_info() {
        let info = get_engine_info();
        assert_eq!(info.name, "xgauntlet-core");
        assert!(!info.version.is_empty());
    }
}
