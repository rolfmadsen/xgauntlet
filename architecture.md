# xGauntlet Domain & Architecture Diagram

🌐 **[Open Interactive Diagram (Pele Playground)](https://pele.run/playground#source=classDiagram%0A++++direction+TB%0A%0A++++%25%25+%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%0A++++%25%25+%F0%9F%8F%9B%EF%B8%8F+xGauntlet+Core+Domain+Model+%28Conceptual+Architecture+-+CONTEXT.md%29%0A++++%25%25+Reflects+domain+entities+and+aggregates.+Operational+errors+and+CLI+flags%0A++++%25%25+are+excluded+in+conceptual+view+%28inspect+via+--level+detailed%29.%0A++++%25%25+%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%3D%0A%0A++++class+AdapterHookVerdict+%7B%0A++++++++%2Ballowed%3A+bool%0A++++++++%2Bdecision%3A+DecisionVerdict%0A++++++++%2Breason%3A+String%0A++++++++%2Breason_code%3A+Option%7Eu32%7E%0A++++%7D%0A%0A++++class+AdapterValidationResult+%7B%0A++++++++%2Bissues%3A+Vec%7EValidationIssue%7E%0A++++++++%2Bvalid%3A+bool%0A++++%7D%0A%0A++++class+AdrReadinessReport+%7B%0A++++++++%2Badr_id%3A+String%0A++++++++%2Bdiagnostics%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Binspected_files%3A+Vec%7EString%7E%0A++++++++%2Bis_valid%3A+bool%0A++++%7D%0A%0A++++class+AntigravityAdapter+%7B%0A++++%7D%0A%0A++++class+ArchitectureConfig+%7B%0A++++++++%2Bexemptions%3A+Vec%7EArchitectureExemption%7E%0A++++++++%2Bfeature_root%3A+String%0A++++++++%2Bforbid_core_imports%3A+Vec%7EString%7E%0A++++++++%2Bforbidden_imports%3A+Vec%7EString%7E%0A++++++++%2Bforbidden_tokens%3A+Vec%7EString%7E%0A++++++++%2Bisolate_features%3A+bool%0A++++++++%2Blayers%3A+Vec%7EString%7E%0A++++++++%2Bmax_cohesion_clusters%3A+Option%7Eusize%7E%0A++++++++%2Bmax_file_lines%3A+Option%7Eusize%7E%0A++++++++%2Bmax_internal_imports%3A+Option%7Eusize%7E%0A++++++++%2Bmax_production_sloc%3A+Option%7Eusize%7E%0A++++++++%2Bmax_test_file_lines%3A+Option%7Eusize%7E%0A++++%7D%0A%0A++++class+ArchitectureExemption+%7B%0A++++++++%2Badr%3A+String%0A++++++++%2Ballow_god_file%3A+bool%0A++++++++%2Ballow_imports%3A+Vec%7EString%7E%0A++++++++%2Bmax_cohesion_clusters%3A+Option%7Eusize%7E%0A++++++++%2Bmax_internal_imports%3A+Option%7Eusize%7E%0A++++++++%2Bmax_lines%3A+Option%7Eusize%7E%0A++++++++%2Bmax_production_sloc%3A+Option%7Eusize%7E%0A++++++++%2Bpath%3A+String%0A++++++++%2Breason%3A+String%0A++++%7D%0A%0A++++class+ArchitectureFinding+%7B%0A++++++++%2Bcategory%3A+ArchitectureFindingCategory%0A++++++++%2Bfile_path%3A+String%0A++++++++%2Bline_number%3A+Option%7Eusize%7E%0A++++++++%2Bmessage%3A+String%0A++++++++%2Bremediation_hint%3A+String%0A++++%7D%0A%0A++++class+ArchitectureFindingCategory+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++ExemptionAdrNotAccepted%0A++++++++ExemptionAdrNotFound%0A++++++++ExemptionCeilingExceeded%0A++++++++ExemptionMissingAdr%0A++++++++FileExceedsMaxLines%0A++++++++ForbiddenImportDetected%0A++++++++ForbiddenTokenDetected%0A++++++++RatchetBaselineUnreadable%0A++++++++RatchetCeilingInflated%0A++++++++StructuralGodFileDetected%0A++++++++TestFileExceedsMaxLines%0A++++%7D%0A%0A++++class+ArchitectureReport+%7B%0A++++++++%2Bfiles_scanned%3A+usize%0A++++++++%2Bfindings%3A+Vec%7EArchitectureFinding%7E%0A++++++++%2Bis_valid%3A+bool%0A++++++++%2Bnotices%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+AttestationReport+%7B%0A++++++++%2BString%7E%0A++++++++%2Bartifact_digest%3A+String%0A++++++++%2Bartifact_path%3A+String%0A++++++++%2Battestation_status%3A+AttestationStatus%0A++++++++%2Bbundle_path%3A+String%0A++++++++%2Bclaims%3A+BTreeMap%7EString%0A++++++++%2Bmatched_subject%3A+Option%7EString%7E%0A++++++++%2Breasons%3A+Vec%7EString%7E%0A++++++++%2Btrust_decision%3A+TrustDecision%0A++++++++%2Bverdict%3A+VerificationVerdict%0A++++%7D%0A%0A++++class+AttestationStatus+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Absent%0A++++++++Invalid%0A++++++++Valid%0A++++%7D%0A%0A++++class+BlastRadiusReport+%7B%0A++++++++%2Baffected_nodes%3A+Vec%7EString%7E%0A++++++++%2Bdirect_dependents%3A+Vec%7EString%7E%0A++++++++%2Bindirect_dependents%3A+Vec%7EString%7E%0A++++++++%2Bmax_depth_reached%3A+usize%0A++++++++%2Btarget%3A+String%0A++++++++%2Btotal_affected_count%3A+usize%0A++++%7D%0A%0A++++class+CapabilityRequest+%7B%0A++++++++%2Baction_type%3A+ToolActionType%0A++++++++%2Bpayload_json%3A+String%0A++++++++%2Braw_tool_name%3A+String%0A++++++++%2Btarget_resource%3A+String%0A++++%7D%0A%0A++++class+CheckStatus+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Error%0A++++++++Failed%0A++++++++Passed%0A++++++++Skipped%0A++++%7D%0A%0A++++class+CheckSummary+%7B%0A++++++++%2Bduration_seconds%3A+f64%0A++++++++%2Bexit_code%3A+i32%0A++++++++%2Blog_digest%3A+String%0A++++++++%2Bname%3A+String%0A++++++++%2Boptional%3A+bool%0A++++++++%2Bpassed%3A+bool%0A++++++++%2Bstatus%3A+CheckStatus%0A++++%7D%0A%0A++++class+CheckpointConfig+%7B%0A++++++++%2Benforce_provenance%3A+bool%0A++++%7D%0A%0A++++class+CheckpointPhase+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Done%0A++++++++Green%0A++++++++Red%0A++++++++Refactor%0A++++++++Spec%0A++++%7D%0A%0A++++class+CheckpointResult+%7B%0A++++++++%2Bautonomous_transition%3A+bool%0A++++++++%2Bcommit_message%3A+String%0A++++++++%2Bcommit_oid%3A+Option%7EString%7E%0A++++++++%2Bdetails%3A+Option%7EString%7E%0A++++++++%2Bhandoff%3A+Option%7ESessionHandoff%7E%0A++++++++%2Bnext_phase%3A+Option%7EString%7E%0A++++++++%2Bphase%3A+CheckpointPhase%0A++++++++%2Bpreflight_passed%3A+bool%0A++++++++%2Breused_verification%3A+bool%0A++++++++%2Bstaged_files%3A+Vec%7EString%7E%0A++++++++%2Btask_id%3A+String%0A++++%7D%0A%0A++++class+ClaudeCodeAdapter+%7B%0A++++%7D%0A%0A++++class+CodexAdapter+%7B%0A++++%7D%0A%0A++++class+CohesionCluster+%7B%0A++++++++%2Bsymbols%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+ConfigValidationIssue+%7B%0A++++++++%2Bcode%3A+String%0A++++++++%2Bfield%3A+Option%7EString%7E%0A++++++++%2Bmessage%3A+String%0A++++++++%2Bremediation%3A+Option%7EString%7E%0A++++++++%2Bseverity%3A+ValidationSeverity%0A++++%7D%0A%0A++++class+ConfigValidationReport+%7B%0A++++++++%2Bis_valid%3A+bool%0A++++++++%2Bissues%3A+Vec%7EConfigValidationIssue%7E%0A++++%7D%0A%0A++++class+DecisionVerdict+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Allow%0A++++++++Ask%0A++++++++Deny%0A++++++++ForceAsk%0A++++%7D%0A%0A++++class+DiagnosticFinding+%7B%0A++++++++%2Bcolumn_number%3A+Option%7Eusize%7E%0A++++++++%2Bfile_path%3A+String%0A++++++++%2Bfinding_type%3A+FindingType%0A++++++++%2Bline_number%3A+Option%7Eusize%7E%0A++++++++%2Bmessage%3A+String%0A++++++++%2Braw_context%3A+String%0A++++++++%2Bremediation_hint%3A+String%0A++++++++%2Btool_name%3A+String%0A++++%7D%0A%0A++++class+DiagnosticReport+%7B%0A++++++++%2Bexit_code%3A+i32%0A++++++++%2Bfindings%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Blayer_name%3A+String%0A++++++++%2Bpassed%3A+bool%0A++++++++%2Bsummary%3A+String%0A++++%7D%0A%0A++++class+DiscoveredHarness+%7B%0A++++++++%2Bconfig_dir%3A+PathBuf%0A++++++++%2Bdetected%3A+bool%0A++++++++%2Bname%3A+String%0A++++++++%2Bplugin_dir%3A+PathBuf%0A++++++++%2Bplugin_installed%3A+bool%0A++++%7D%0A%0A++++class+DoctorCategory+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Engine%0A++++++++Git%0A++++++++Governance%0A++++++++Harnesses%0A++++++++Host%0A++++++++Toolchains%0A++++%7D%0A%0A++++class+DoctorCheckItem+%7B%0A++++++++%2Bcategory%3A+DoctorCategory%0A++++++++%2Bdetail%3A+Option%7EString%7E%0A++++++++%2Bduration_ms%3A+u64%0A++++++++%2Bmessage%3A+String%0A++++++++%2Bname%3A+String%0A++++++++%2Bremediation%3A+Option%7EString%7E%0A++++++++%2Bstatus%3A+DoctorCheckStatus%0A++++%7D%0A%0A++++class+DoctorCheckStatus+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Fail%0A++++++++Info%0A++++++++Pass%0A++++++++Warn%0A++++%7D%0A%0A++++class+DoctorReport+%7B%0A++++++++%2Bchecks%3A+Vec%7EDoctorCheckItem%7E%0A++++++++%2Bduration_total_ms%3A+u64%0A++++++++%2Bengine_version%3A+String%0A++++++++%2Bfailed_count%3A+usize%0A++++++++%2Binfo_count%3A+usize%0A++++++++%2Bpassed_count%3A+usize%0A++++++++%2Btarget_platform%3A+String%0A++++++++%2Btimestamp%3A+String%0A++++++++%2Bverdict%3A+DoctorVerdict%0A++++++++%2Bwarn_count%3A+usize%0A++++++++%2Bworkspace%3A+PathBuf%0A++++%7D%0A%0A++++class+DoctorVerdict+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Critical%0A++++++++Degraded%0A++++++++Healthy%0A++++%7D%0A%0A++++class+EdgeType+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Calls%0A++++++++Defines%0A++++++++DependsOn%0A++++++++Exports%0A++++++++Implements%0A++++++++Imports%0A++++%7D%0A%0A++++class+EnforcementContext+%7B%0A++++++++%2Bactive_task_id%3A+String%0A++++++++%2Ballowed_scopes%3A+Vec%7EString%7E%0A++++++++%2Ballowed_test_targets%3A+Vec%7EString%7E%0A++++++++%2Bhas_active_task%3A+bool%0A++++++++%2Bread_only%3A+bool%0A++++++++%2Bworkspace_id%3A+String%0A++++%7D%0A%0A++++class+ExecutionMetadata+%7B%0A++++++++%2BString%7E%0A++++++++%2Benvironment%3A+BTreeMap%7EString%0A++++++++%2Bfinished_at%3A+String%0A++++++++%2Bstarted_at%3A+String%0A++++++++%2Btotal_duration_seconds%3A+f64%0A++++%7D%0A%0A++++class+ExecutionOrigin+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++CiProtected%0A++++++++CiUnprivileged%0A++++++++Local%0A++++%7D%0A%0A++++class+FindingType+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++DriftDetected%0A++++++++GeneralError%0A++++++++InvariantViolation%0A++++++++LintError%0A++++++++MutantSurvived%0A++++++++PropertyViolation%0A++++++++TestFailure%0A++++++++TypeMismatch%0A++++++++Warning%0A++++%7D%0A%0A++++class+GauntletConfig+%7B%0A++++++++%2Barchitecture%3A+ArchitectureConfig%0A++++++++%2Bcheckpoint%3A+CheckpointConfig%0A++++++++%2Bevidence_file%3A+String%0A++++++++%2Bevidence_markdown_file%3A+String%0A++++++++%2Blayers%3A+Vec%7ELayerConfig%7E%0A++++++++%2Bmulti_agent%3A+MultiAgentConfig%0A++++++++%2Bpaths%3A+PathsConfig%0A++++++++%2Bsave_evidence%3A+bool%0A++++++++%2Bstack%3A+String%0A++++%7D%0A%0A++++class+GauntletReport+%7B%0A++++++++%2Blayers%3A+Vec%7ELayerResult%7E%0A++++++++%2Bsuccess%3A+bool%0A++++++++%2Btotal_duration_seconds%3A+f64%0A++++%7D%0A%0A++++class+GlossaryDriftReport+%7B%0A++++++++%2Bavoid_violations%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Bdiagnostics%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Bis_valid%3A+bool%0A++++++++%2Borphan_models%3A+Vec%7EString%7E%0A++++++++%2Bphantom_terms%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+HarnessAdapter+%7B%0A++++++++%3C%3Cinterface%3E%3E%0A++++%7D%0A%0A++++class+LayerConfig+%7B%0A++++++++%2Bcommand%3A+Vec%7EString%7E%0A++++++++%2Bfail_on_output%3A+bool%0A++++++++%2Bname%3A+String%0A++++++++%2Boptional%3A+bool%0A++++++++%2Btimeout_seconds%3A+f64%0A++++%7D%0A%0A++++class+LayerDefinition+%7B%0A++++++++%2Bcommand%3A+Vec%7EString%7E%0A++++++++%2Bfail_on_output%3A+bool%0A++++++++%2Bname%3A+String%0A++++++++%2Boptional%3A+bool%0A++++++++%2Brequirement%3A+LayerRequirement%0A++++++++%2Btimeout_seconds%3A+f64%0A++++%7D%0A%0A++++class+LayerExecutionStatus+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Error%0A++++++++Failed%0A++++++++Passed%0A++++++++Skipped%0A++++++++TimedOut%0A++++++++Unavailable%0A++++%7D%0A%0A++++class+LayerRequirement+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Optional%0A++++++++Required%0A++++%7D%0A%0A++++class+LayerResult+%7B%0A++++++++%2Bduration_seconds%3A+f64%0A++++++++%2Bexit_code%3A+i32%0A++++++++%2Blog_file%3A+Option%7EString%7E%0A++++++++%2Bname%3A+String%0A++++++++%2Boutput%3A+String%0A++++++++%2Bpassed%3A+bool%0A++++++++%2Brequirement%3A+LayerRequirement%0A++++++++%2Bstatus%3A+LayerExecutionStatus%0A++++++++%2Btimeout_seconds%3A+f64%0A++++%7D%0A%0A++++class+MigrationItem+%7B%0A++++++++%2Bchanges%3A+Vec%7EString%7E%0A++++++++%2Bdescription%3A+String%0A++++++++%2Bfile%3A+PathBuf%0A++++%7D%0A%0A++++class+MigrationReport+%7B%0A++++++++%2Bfiles_modified%3A+Vec%7EPathBuf%7E%0A++++++++%2Bis_success%3A+bool%0A++++++++%2Bitems%3A+Vec%7EMigrationItem%7E%0A++++%7D%0A%0A++++class+MistralAdapter+%7B%0A++++%7D%0A%0A++++class+MultiAgentConfig+%7B%0A++++++++%2Ballow_coordinated_inherit%3A+bool%0A++++++++%2Bshare_cargo_target_dir%3A+bool%0A++++%7D%0A%0A++++class+NodeType+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Class%0A++++++++File%0A++++++++Function%0A++++++++Interface%0A++++++++Module%0A++++++++Package%0A++++++++Struct%0A++++++++Unknown%0A++++%7D%0A%0A++++class+NormalizedToolCall+%7B%0A++++++++%2Baction_type%3A+ToolActionType%0A++++++++%2Bpayload%3A+Value%0A++++++++%2Braw_tool_name%3A+String%0A++++++++%2Btarget_resource%3A+String%0A++++%7D%0A%0A++++class+PathsConfig+%7B%0A++++++++%2Bcoding_standards_file%3A+String%0A++++++++%2Bcontext_file%3A+String%0A++++++++%2Bdiagram_file%3A+String%0A++++++++%2Bspec_file%3A+String%0A++++++++%2Btasks_dir%3A+String%0A++++%7D%0A%0A++++class+PluginInstallReport+%7B%0A++++++++%2Bdiscovered_harnesses%3A+Vec%7EDiscoveredHarness%7E%0A++++++++%2Bis_dry_run%3A+bool%0A++++++++%2Bsuccess%3A+bool%0A++++++++%2Btargets%3A+Vec%7EPluginTargetInstallReport%7E%0A++++%7D%0A%0A++++class+PluginInstallStatus+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++DryRunSimulated%0A++++++++Installed%0A++++++++SkippedExisting%0A++++++++UpToDate%0A++++%7D%0A%0A++++class+PluginTargetInstallReport+%7B%0A++++++++%2Bfiles_skipped%3A+Vec%7EPathBuf%7E%0A++++++++%2Bfiles_written%3A+Vec%7EPathBuf%7E%0A++++++++%2Bharness%3A+String%0A++++++++%2Bstatus%3A+PluginInstallStatus%0A++++++++%2Btarget_dir%3A+PathBuf%0A++++%7D%0A%0A++++class+PolicyDecision+%7B%0A++++++++%2Breason%3A+String%0A++++++++%2Breason_code%3A+u32%0A++++++++%2Bverdict%3A+DecisionVerdict%0A++++%7D%0A%0A++++class+ReleaseFinding+%7B%0A++++++++%2Bcategory%3A+ReleaseFindingCategory%0A++++++++%2Bfile_path%3A+String%0A++++++++%2Bmessage%3A+String%0A++++++++%2Bremediation_hint%3A+String%0A++++%7D%0A%0A++++class+ReleaseFindingCategory+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++ChangelogVersionMismatch%0A++++++++ConfigVersionMismatch%0A++++++++DirtyWorktree%0A++++++++GeneralError%0A++++++++MissingChangelog%0A++++++++MissingManifest%0A++++++++UnformattedCode%0A++++++++UnreferencedAdr%0A++++%7D%0A%0A++++class+ReleaseReadinessReport+%7B%0A++++++++%2BString%7E%0A++++++++%2Bchangelog_versions%3A+Vec%7EString%7E%0A++++++++%2Bdeclared_version%3A+String%0A++++++++%2Bdiagnostics%3A+Vec%7EReleaseFinding%7E%0A++++++++%2Bduration_ms%3A+u64%0A++++++++%2Binspected_files%3A+Vec%7EString%7E%0A++++++++%2Bis_ready%3A+bool%0A++++++++%2Bunreferenced_adrs%3A+Vec%7EString%7E%0A++++++++%2Bversions_by_source%3A+BTreeMap%7EString%0A++++%7D%0A%0A++++class+ScaffoldAction+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Created%0A++++++++Overwritten%0A++++++++Skipped%0A++++++++WouldCreate%0A++++++++WouldOverwrite%0A++++++++WouldSkip%0A++++%7D%0A%0A++++class+ScaffoldFileReport+%7B%0A++++++++%2Baction%3A+ScaffoldAction%0A++++++++%2Bpath%3A+String%0A++++++++%2Breason%3A+Option%7EString%7E%0A++++%7D%0A%0A++++class+ScaffoldResult+%7B%0A++++++++%2Bcreated_count%3A+usize%0A++++++++%2Bfiles%3A+Vec%7EScaffoldFileReport%7E%0A++++++++%2Bis_success%3A+bool%0A++++++++%2Boverwritten_count%3A+usize%0A++++++++%2Bskipped_count%3A+usize%0A++++++++%2Bstack%3A+String%0A++++++++%2Bworkspace%3A+PathBuf%0A++++%7D%0A%0A++++class+SessionHandoff+%7B%0A++++++++%2Bbranch%3A+String%0A++++++++%2Bcommit_oid%3A+String%0A++++++++%2Bcommits_ahead%3A+usize%0A++++++++%2Bformatted_card%3A+String%0A++++++++%2Bis_clean%3A+bool%0A++++++++%2Bnext_role%3A+String%0A++++++++%2Btask_id%3A+String%0A++++%7D%0A%0A++++class+SpecReadinessReport+%7B%0A++++++++%2Bacceptance_criteria%3A+Vec%7EString%7E%0A++++++++%2Bdiagnostics%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Binspected_files%3A+Vec%7EString%7E%0A++++++++%2Bis_valid%3A+bool%0A++++++++%2Bmust_not_rules%3A+Vec%7EString%7E%0A++++++++%2Btask_id%3A+String%0A++++%7D%0A%0A++++class+StackProfile+%7B%0A++++++++%2Bdefault_layers%3A+Vec%7ELayerConfig%7E%0A++++++++%2Bdescription%3A+String%0A++++++++%2Bdetection_files%3A+Vec%7EString%7E%0A++++++++%2Bname%3A+String%0A++++%7D%0A%0A++++class+StructuralMetrics+%7B%0A++++++++%2Bcohesion_clusters%3A+Vec%7ECohesionCluster%7E%0A++++++++%2Binternal_imports%3A+Vec%7EString%7E%0A++++++++%2Bproduction_sloc%3A+usize%0A++++%7D%0A%0A++++class+TaskContract+%7B%0A++++++++%2Bacceptance_criteria%3A+Vec%7EString%7E%0A++++++++%2Btask_digest%3A+String%0A++++++++%2Btask_id%3A+String%0A++++++++%2Btask_title%3A+String%0A++++++++%2Bunresolved_criteria%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+TaskPackageInfo+%7B%0A++++++++%2Bacceptance_criteria%3A+Vec%7EString%7E%0A++++++++%2Bdomain%3A+Option%7EString%7E%0A++++++++%2Bfeature%3A+Option%7EString%7E%0A++++++++%2Bintent%3A+Option%7EString%7E%0A++++++++%2Bmetadata%3A+Option%7EOkfMetadata%7E%0A++++++++%2Bmust_not%3A+Vec%7EString%7E%0A++++++++%2Bpurpose%3A+String%0A++++++++%2Bscope%3A+Vec%7EString%7E%0A++++++++%2Bspec_ref%3A+Option%7EString%7E%0A++++++++%2Bstatus%3A+TaskStatus%0A++++++++%2Btask_id%3A+String%0A++++++++%2Btest_refs%3A+Vec%7EString%7E%0A++++++++%2Btitle%3A+String%0A++++++++%2Bunresolved_criteria%3A+Vec%7EString%7E%0A++++%7D%0A%0A++++class+TaskStatus+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Active%0A++++++++Completed%0A++++++++Deprecated%0A++++++++Done%0A++++++++Draft%0A++++++++InProgress%0A++++++++Rejected%0A++++++++Reopened%0A++++++++Superseded%0A++++++++Todo%0A++++++++Unknown%0A++++++++Wip%0A++++%7D%0A%0A++++class+ToolActionType+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Delegate%0A++++++++ExecuteCommand%0A++++++++Other%0A++++++++ReadFile%0A++++++++WriteFile%0A++++%7D%0A%0A++++class+TopologyEdge+%7B%0A++++++++%2BString%7E%0A++++++++%2Bedge_type%3A+EdgeType%0A++++++++%2Bfrom%3A+String%0A++++++++%2Bmetadata%3A+HashMap%7EString%0A++++++++%2Bto%3A+String%0A++++++++%2Bweight%3A+Option%7Eu32%7E%0A++++%7D%0A%0A++++class+TopologyGraph+%7B%0A++++++++%2BTopologyNode%7E%0A++++++++%2Bblast_radius%3A+Option%7EBlastRadiusReport%7E%0A++++++++%2Bedges%3A+Vec%7ETopologyEdge%7E%0A++++++++%2Bnodes%3A+HashMap%7EString%0A++++%7D%0A%0A++++class+TopologyNode+%7B%0A++++++++%2BString%7E%0A++++++++%2Bend_line%3A+Option%7Eusize%7E%0A++++++++%2Bid%3A+String%0A++++++++%2Bmetadata%3A+HashMap%7EString%0A++++++++%2Bname%3A+String%0A++++++++%2Bnode_type%3A+NodeType%0A++++++++%2Bpath%3A+String%0A++++++++%2Bsignature%3A+Option%7EString%7E%0A++++++++%2Bstart_line%3A+Option%7Eusize%7E%0A++++%7D%0A%0A++++class+TrustDecision+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Accepted%0A++++++++PolicyRejected%0A++++%7D%0A%0A++++class+ValidationIssue+%7B%0A++++++++%2Bmessage%3A+String%0A++++++++%2Bpath%3A+String%0A++++++++%2Bseverity%3A+ValidationSeverity%0A++++%7D%0A%0A++++class+ValidationSeverity+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Error%0A++++++++Warning%0A++++%7D%0A%0A++++class+VcsMetadata+%7B%0A++++++++%2Bcommit%3A+String%0A++++++++%2Bhead%3A+String%0A++++++++%2Bis_dirty%3A+bool%0A++++++++%2Bvcs_type%3A+String%0A++++%7D%0A%0A++++class+VerificationReport+%7B%0A++++++++%2Battestation%3A+Option%7EAttestationReport%7E%0A++++++++%2Bchecks%3A+Vec%7ECheckSummary%7E%0A++++++++%2Bdiagnostics%3A+Vec%7EDiagnosticFinding%7E%0A++++++++%2Bexecution_metadata%3A+ExecutionMetadata%0A++++++++%2Bexecution_origin%3A+ExecutionOrigin%0A++++++++%2Blineage%3A+SessionLineageTrail%7E%0A++++++++%2Bproof_mode%3A+Option%7EString%7E%0A++++++++%2Bschema%3A+String%0A++++++++%2Bschema_version%3A+String%0A++++++++%2Btask_contract%3A+TaskContract%0A++++++++%2Btest_provenance%3A+TestProvenanceEvidence%7E%7E%0A++++++++%2Bverdict%3A+VerificationVerdict%0A++++++++%2Bworkspace_state%3A+WorkspaceState%0A++++%7D%0A%0A++++class+VerificationVerdict+%7B%0A++++++++%3C%3Cenumeration%3E%3E%0A++++++++Error%0A++++++++Failed%0A++++++++Incomplete%0A++++++++Partial%0A++++++++Passed%0A++++++++Skipped%0A++++%7D%0A%0A++++class+WorkspaceState+%7B%0A++++++++%2Bcheck_definitions_digest%3A+String%0A++++++++%2Bconfig_digest%3A+String%0A++++++++%2Bincluded_files_count%3A+usize%0A++++++++%2Bmanifest_version%3A+String%0A++++++++%2Bpolicy_digest%3A+String%0A++++++++%2Bsource_content_digest%3A+String%0A++++++++%2Bsource_manifest_digest_post%3A+String%0A++++++++%2Bsource_manifest_digest_pre%3A+String%0A++++++++%2Btask_digest%3A+String%0A++++++++%2Bvcs%3A+Option%7EVcsMetadata%7E%0A++++%7D%0A%0A++++AdapterHookVerdict+*--+DecisionVerdict+%3A+decision%0A++++AdapterValidationResult+*--+ValidationIssue+%3A+issues%0A++++AdrReadinessReport+*--+DiagnosticFinding+%3A+diagnostics%0A++++AntigravityAdapter+..%7C%3E+HarnessAdapter%0A++++ArchitectureConfig+*--+ArchitectureExemption+%3A+exemptions%0A++++ArchitectureFinding+*--+ArchitectureFindingCategory+%3A+category%0A++++ArchitectureReport+*--+ArchitectureFinding+%3A+findings%0A++++AttestationReport+*--+AttestationStatus+%3A+attestation_status%0A++++AttestationReport+*--+TrustDecision+%3A+trust_decision%0A++++AttestationReport+*--+VerificationVerdict+%3A+verdict%0A++++CapabilityRequest+*--+ToolActionType+%3A+action_type%0A++++CheckSummary+*--+CheckStatus+%3A+status%0A++++CheckpointResult+*--+CheckpointPhase+%3A+phase%0A++++CheckpointResult+*--+SessionHandoff+%3A+handoff%0A++++ClaudeCodeAdapter+..%7C%3E+HarnessAdapter%0A++++CodexAdapter+..%7C%3E+HarnessAdapter%0A++++ConfigValidationIssue+*--+ValidationSeverity+%3A+severity%0A++++ConfigValidationReport+*--+ConfigValidationIssue+%3A+issues%0A++++DiagnosticFinding+*--+FindingType+%3A+finding_type%0A++++DiagnosticReport+*--+DiagnosticFinding+%3A+findings%0A++++DoctorCheckItem+*--+DoctorCategory+%3A+category%0A++++DoctorCheckItem+*--+DoctorCheckStatus+%3A+status%0A++++DoctorReport+*--+DoctorCheckItem+%3A+checks%0A++++DoctorReport+*--+DoctorVerdict+%3A+verdict%0A++++GauntletConfig+*--+ArchitectureConfig+%3A+architecture%0A++++GauntletConfig+*--+CheckpointConfig+%3A+checkpoint%0A++++GauntletConfig+*--+LayerConfig+%3A+layers%0A++++GauntletConfig+*--+MultiAgentConfig+%3A+multi_agent%0A++++GauntletConfig+*--+PathsConfig+%3A+paths%0A++++GauntletReport+*--+LayerResult+%3A+layers%0A++++GlossaryDriftReport+*--+DiagnosticFinding+%3A+avoid_violations%0A++++GlossaryDriftReport+*--+DiagnosticFinding+%3A+diagnostics%0A++++LayerDefinition+*--+LayerRequirement+%3A+requirement%0A++++LayerResult+*--+LayerExecutionStatus+%3A+status%0A++++LayerResult+*--+LayerRequirement+%3A+requirement%0A++++MigrationReport+*--+MigrationItem+%3A+items%0A++++MistralAdapter+..%7C%3E+HarnessAdapter%0A++++NormalizedToolCall+*--+ToolActionType+%3A+action_type%0A++++PluginInstallReport+*--+DiscoveredHarness+%3A+discovered_harnesses%0A++++PluginInstallReport+*--+PluginTargetInstallReport+%3A+targets%0A++++PluginTargetInstallReport+*--+PluginInstallStatus+%3A+status%0A++++PolicyDecision+*--+DecisionVerdict+%3A+verdict%0A++++PolicyDecision+*--+EnforcementContext+%3A+context%0A++++ReleaseFinding+*--+ReleaseFindingCategory+%3A+category%0A++++ReleaseReadinessReport+*--+ReleaseFinding+%3A+diagnostics%0A++++ScaffoldFileReport+*--+ScaffoldAction+%3A+action%0A++++ScaffoldResult+*--+ScaffoldFileReport+%3A+files%0A++++SpecReadinessReport+*--+DiagnosticFinding+%3A+diagnostics%0A++++StackProfile+*--+LayerConfig+%3A+default_layers%0A++++StructuralMetrics+*--+CohesionCluster+%3A+cohesion_clusters%0A++++TaskPackageInfo+*--+TaskStatus+%3A+status%0A++++TopologyEdge+*--+EdgeType+%3A+edge_type%0A++++TopologyGraph+*--+BlastRadiusReport+%3A+blast_radius%0A++++TopologyGraph+*--+TopologyEdge+%3A+edges%0A++++TopologyNode+*--+NodeType+%3A+node_type%0A++++ValidationIssue+*--+ValidationSeverity+%3A+severity%0A++++VerificationReport+*--+AttestationReport+%3A+attestation%0A++++VerificationReport+*--+CheckSummary+%3A+checks%0A++++VerificationReport+*--+DiagnosticFinding+%3A+diagnostics%0A++++VerificationReport+*--+ExecutionMetadata+%3A+execution_metadata%0A++++VerificationReport+*--+ExecutionOrigin+%3A+execution_origin%0A++++VerificationReport+*--+TaskContract+%3A+task_contract%0A++++VerificationReport+*--+VerificationVerdict+%3A+verdict%0A++++VerificationReport+*--+WorkspaceState+%3A+workspace_state%0A++++WorkspaceState+*--+VcsMetadata+%3A+vcs)** • 💻 `xgauntlet topology open`

> Automatisk synkroniseret fra kodebasens AST via `xgauntlet verify --save`.

## 🧩 Feature-Scoped Diagrams

- [`adapters`](docs/architecture/adapters.md)
- [`architecture`](docs/architecture/architecture.md)
- [`checkpoint`](docs/architecture/checkpoint.md)
- [`config`](docs/architecture/config.md)
- [`diagnostics`](docs/architecture/diagnostics.md)
- [`doctor`](docs/architecture/doctor.md)
- [`evidence`](docs/architecture/evidence.md)
- [`gauntlet`](docs/architecture/gauntlet.md)
- [`migration`](docs/architecture/migration.md)
- [`plugin`](docs/architecture/plugin.md)
- [`policy`](docs/architecture/policy.md)
- [`release`](docs/architecture/release.md)
- [`scaffold`](docs/architecture/scaffold.md)
- [`tasks`](docs/architecture/tasks.md)
- [`topology`](docs/architecture/topology.md)

## 🗺️ Full Domain Model

```mermaid
classDiagram
    direction TB

    %% ====================================================================
    %% 🏛️ xGauntlet Core Domain Model (Conceptual Architecture - CONTEXT.md)
    %% Reflects domain entities and aggregates. Operational errors and CLI flags
    %% are excluded in conceptual view (inspect via --level detailed).
    %% ====================================================================

    class AdapterHookVerdict {
        +allowed: bool
        +decision: DecisionVerdict
        +reason: String
        +reason_code: Option~u32~
    }

    class AdapterValidationResult {
        +issues: Vec~ValidationIssue~
        +valid: bool
    }

    class AdrReadinessReport {
        +adr_id: String
        +diagnostics: Vec~DiagnosticFinding~
        +inspected_files: Vec~String~
        +is_valid: bool
    }

    class AntigravityAdapter {
    }

    class ArchitectureConfig {
        +exemptions: Vec~ArchitectureExemption~
        +feature_root: String
        +forbid_core_imports: Vec~String~
        +forbidden_imports: Vec~String~
        +forbidden_tokens: Vec~String~
        +isolate_features: bool
        +layers: Vec~String~
        +max_cohesion_clusters: Option~usize~
        +max_file_lines: Option~usize~
        +max_internal_imports: Option~usize~
        +max_production_sloc: Option~usize~
        +max_test_file_lines: Option~usize~
    }

    class ArchitectureExemption {
        +adr: String
        +allow_god_file: bool
        +allow_imports: Vec~String~
        +max_cohesion_clusters: Option~usize~
        +max_internal_imports: Option~usize~
        +max_lines: Option~usize~
        +max_production_sloc: Option~usize~
        +path: String
        +reason: String
    }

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

    class AttestationReport {
        +String~
        +artifact_digest: String
        +artifact_path: String
        +attestation_status: AttestationStatus
        +bundle_path: String
        +claims: BTreeMap~String
        +matched_subject: Option~String~
        +reasons: Vec~String~
        +trust_decision: TrustDecision
        +verdict: VerificationVerdict
    }

    class AttestationStatus {
        <<enumeration>>
        Absent
        Invalid
        Valid
    }

    class BlastRadiusReport {
        +affected_nodes: Vec~String~
        +direct_dependents: Vec~String~
        +indirect_dependents: Vec~String~
        +max_depth_reached: usize
        +target: String
        +total_affected_count: usize
    }

    class CapabilityRequest {
        +action_type: ToolActionType
        +payload_json: String
        +raw_tool_name: String
        +target_resource: String
    }

    class CheckStatus {
        <<enumeration>>
        Error
        Failed
        Passed
        Skipped
    }

    class CheckSummary {
        +duration_seconds: f64
        +exit_code: i32
        +log_digest: String
        +name: String
        +optional: bool
        +passed: bool
        +status: CheckStatus
    }

    class CheckpointConfig {
        +enforce_provenance: bool
    }

    class CheckpointPhase {
        <<enumeration>>
        Done
        Green
        Red
        Refactor
        Spec
    }

    class CheckpointResult {
        +autonomous_transition: bool
        +commit_message: String
        +commit_oid: Option~String~
        +details: Option~String~
        +handoff: Option~SessionHandoff~
        +next_phase: Option~String~
        +phase: CheckpointPhase
        +preflight_passed: bool
        +reused_verification: bool
        +staged_files: Vec~String~
        +task_id: String
    }

    class ClaudeCodeAdapter {
    }

    class CodexAdapter {
    }

    class CohesionCluster {
        +symbols: Vec~String~
    }

    class ConfigValidationIssue {
        +code: String
        +field: Option~String~
        +message: String
        +remediation: Option~String~
        +severity: ValidationSeverity
    }

    class ConfigValidationReport {
        +is_valid: bool
        +issues: Vec~ConfigValidationIssue~
    }

    class DecisionVerdict {
        <<enumeration>>
        Allow
        Ask
        Deny
        ForceAsk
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

    class DiagnosticReport {
        +exit_code: i32
        +findings: Vec~DiagnosticFinding~
        +layer_name: String
        +passed: bool
        +summary: String
    }

    class DiscoveredHarness {
        +config_dir: PathBuf
        +detected: bool
        +name: String
        +plugin_dir: PathBuf
        +plugin_installed: bool
    }

    class DoctorCategory {
        <<enumeration>>
        Engine
        Git
        Governance
        Harnesses
        Host
        Toolchains
    }

    class DoctorCheckItem {
        +category: DoctorCategory
        +detail: Option~String~
        +duration_ms: u64
        +message: String
        +name: String
        +remediation: Option~String~
        +status: DoctorCheckStatus
    }

    class DoctorCheckStatus {
        <<enumeration>>
        Fail
        Info
        Pass
        Warn
    }

    class DoctorReport {
        +checks: Vec~DoctorCheckItem~
        +duration_total_ms: u64
        +engine_version: String
        +failed_count: usize
        +info_count: usize
        +passed_count: usize
        +target_platform: String
        +timestamp: String
        +verdict: DoctorVerdict
        +warn_count: usize
        +workspace: PathBuf
    }

    class DoctorVerdict {
        <<enumeration>>
        Critical
        Degraded
        Healthy
    }

    class EdgeType {
        <<enumeration>>
        Calls
        Defines
        DependsOn
        Exports
        Implements
        Imports
    }

    class EnforcementContext {
        +active_task_id: String
        +allowed_scopes: Vec~String~
        +allowed_test_targets: Vec~String~
        +has_active_task: bool
        +read_only: bool
        +workspace_id: String
    }

    class ExecutionMetadata {
        +String~
        +environment: BTreeMap~String
        +finished_at: String
        +started_at: String
        +total_duration_seconds: f64
    }

    class ExecutionOrigin {
        <<enumeration>>
        CiProtected
        CiUnprivileged
        Local
    }

    class FindingType {
        <<enumeration>>
        DriftDetected
        GeneralError
        InvariantViolation
        LintError
        MutantSurvived
        PropertyViolation
        TestFailure
        TypeMismatch
        Warning
    }

    class GauntletConfig {
        +architecture: ArchitectureConfig
        +checkpoint: CheckpointConfig
        +evidence_file: String
        +evidence_markdown_file: String
        +layers: Vec~LayerConfig~
        +multi_agent: MultiAgentConfig
        +paths: PathsConfig
        +save_evidence: bool
        +stack: String
    }

    class GauntletReport {
        +layers: Vec~LayerResult~
        +success: bool
        +total_duration_seconds: f64
    }

    class GlossaryDriftReport {
        +avoid_violations: Vec~DiagnosticFinding~
        +diagnostics: Vec~DiagnosticFinding~
        +is_valid: bool
        +orphan_models: Vec~String~
        +phantom_terms: Vec~String~
    }

    class HarnessAdapter {
        <<interface>>
    }

    class LayerConfig {
        +command: Vec~String~
        +fail_on_output: bool
        +name: String
        +optional: bool
        +timeout_seconds: f64
    }

    class LayerDefinition {
        +command: Vec~String~
        +fail_on_output: bool
        +name: String
        +optional: bool
        +requirement: LayerRequirement
        +timeout_seconds: f64
    }

    class LayerExecutionStatus {
        <<enumeration>>
        Error
        Failed
        Passed
        Skipped
        TimedOut
        Unavailable
    }

    class LayerRequirement {
        <<enumeration>>
        Optional
        Required
    }

    class LayerResult {
        +duration_seconds: f64
        +exit_code: i32
        +log_file: Option~String~
        +name: String
        +output: String
        +passed: bool
        +requirement: LayerRequirement
        +status: LayerExecutionStatus
        +timeout_seconds: f64
    }

    class MigrationItem {
        +changes: Vec~String~
        +description: String
        +file: PathBuf
    }

    class MigrationReport {
        +files_modified: Vec~PathBuf~
        +is_success: bool
        +items: Vec~MigrationItem~
    }

    class MistralAdapter {
    }

    class MultiAgentConfig {
        +allow_coordinated_inherit: bool
        +share_cargo_target_dir: bool
    }

    class NodeType {
        <<enumeration>>
        Class
        File
        Function
        Interface
        Module
        Package
        Struct
        Unknown
    }

    class NormalizedToolCall {
        +action_type: ToolActionType
        +payload: Value
        +raw_tool_name: String
        +target_resource: String
    }

    class PathsConfig {
        +coding_standards_file: String
        +context_file: String
        +diagram_file: String
        +spec_file: String
        +tasks_dir: String
    }

    class PluginInstallReport {
        +discovered_harnesses: Vec~DiscoveredHarness~
        +is_dry_run: bool
        +success: bool
        +targets: Vec~PluginTargetInstallReport~
    }

    class PluginInstallStatus {
        <<enumeration>>
        DryRunSimulated
        Installed
        SkippedExisting
        UpToDate
    }

    class PluginTargetInstallReport {
        +files_skipped: Vec~PathBuf~
        +files_written: Vec~PathBuf~
        +harness: String
        +status: PluginInstallStatus
        +target_dir: PathBuf
    }

    class PolicyDecision {
        +reason: String
        +reason_code: u32
        +verdict: DecisionVerdict
    }

    class ReleaseFinding {
        +category: ReleaseFindingCategory
        +file_path: String
        +message: String
        +remediation_hint: String
    }

    class ReleaseFindingCategory {
        <<enumeration>>
        ChangelogVersionMismatch
        ConfigVersionMismatch
        DirtyWorktree
        GeneralError
        MissingChangelog
        MissingManifest
        UnformattedCode
        UnreferencedAdr
    }

    class ReleaseReadinessReport {
        +String~
        +changelog_versions: Vec~String~
        +declared_version: String
        +diagnostics: Vec~ReleaseFinding~
        +duration_ms: u64
        +inspected_files: Vec~String~
        +is_ready: bool
        +unreferenced_adrs: Vec~String~
        +versions_by_source: BTreeMap~String
    }

    class ScaffoldAction {
        <<enumeration>>
        Created
        Overwritten
        Skipped
        WouldCreate
        WouldOverwrite
        WouldSkip
    }

    class ScaffoldFileReport {
        +action: ScaffoldAction
        +path: String
        +reason: Option~String~
    }

    class ScaffoldResult {
        +created_count: usize
        +files: Vec~ScaffoldFileReport~
        +is_success: bool
        +overwritten_count: usize
        +skipped_count: usize
        +stack: String
        +workspace: PathBuf
    }

    class SessionHandoff {
        +branch: String
        +commit_oid: String
        +commits_ahead: usize
        +formatted_card: String
        +is_clean: bool
        +next_role: String
        +task_id: String
    }

    class SpecReadinessReport {
        +acceptance_criteria: Vec~String~
        +diagnostics: Vec~DiagnosticFinding~
        +inspected_files: Vec~String~
        +is_valid: bool
        +must_not_rules: Vec~String~
        +task_id: String
    }

    class StackProfile {
        +default_layers: Vec~LayerConfig~
        +description: String
        +detection_files: Vec~String~
        +name: String
    }

    class StructuralMetrics {
        +cohesion_clusters: Vec~CohesionCluster~
        +internal_imports: Vec~String~
        +production_sloc: usize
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

    class ToolActionType {
        <<enumeration>>
        Delegate
        ExecuteCommand
        Other
        ReadFile
        WriteFile
    }

    class TopologyEdge {
        +String~
        +edge_type: EdgeType
        +from: String
        +metadata: HashMap~String
        +to: String
        +weight: Option~u32~
    }

    class TopologyGraph {
        +TopologyNode~
        +blast_radius: Option~BlastRadiusReport~
        +edges: Vec~TopologyEdge~
        +nodes: HashMap~String
    }

    class TopologyNode {
        +String~
        +end_line: Option~usize~
        +id: String
        +metadata: HashMap~String
        +name: String
        +node_type: NodeType
        +path: String
        +signature: Option~String~
        +start_line: Option~usize~
    }

    class TrustDecision {
        <<enumeration>>
        Accepted
        PolicyRejected
    }

    class ValidationIssue {
        +message: String
        +path: String
        +severity: ValidationSeverity
    }

    class ValidationSeverity {
        <<enumeration>>
        Error
        Warning
    }

    class VcsMetadata {
        +commit: String
        +head: String
        +is_dirty: bool
        +vcs_type: String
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

    class VerificationVerdict {
        <<enumeration>>
        Error
        Failed
        Incomplete
        Partial
        Passed
        Skipped
    }

    class WorkspaceState {
        +check_definitions_digest: String
        +config_digest: String
        +included_files_count: usize
        +manifest_version: String
        +policy_digest: String
        +source_content_digest: String
        +source_manifest_digest_post: String
        +source_manifest_digest_pre: String
        +task_digest: String
        +vcs: Option~VcsMetadata~
    }

    AdapterHookVerdict *-- DecisionVerdict : decision
    AdapterValidationResult *-- ValidationIssue : issues
    AdrReadinessReport *-- DiagnosticFinding : diagnostics
    AntigravityAdapter ..|> HarnessAdapter
    ArchitectureConfig *-- ArchitectureExemption : exemptions
    ArchitectureFinding *-- ArchitectureFindingCategory : category
    ArchitectureReport *-- ArchitectureFinding : findings
    AttestationReport *-- AttestationStatus : attestation_status
    AttestationReport *-- TrustDecision : trust_decision
    AttestationReport *-- VerificationVerdict : verdict
    CapabilityRequest *-- ToolActionType : action_type
    CheckSummary *-- CheckStatus : status
    CheckpointResult *-- CheckpointPhase : phase
    CheckpointResult *-- SessionHandoff : handoff
    ClaudeCodeAdapter ..|> HarnessAdapter
    CodexAdapter ..|> HarnessAdapter
    ConfigValidationIssue *-- ValidationSeverity : severity
    ConfigValidationReport *-- ConfigValidationIssue : issues
    DiagnosticFinding *-- FindingType : finding_type
    DiagnosticReport *-- DiagnosticFinding : findings
    DoctorCheckItem *-- DoctorCategory : category
    DoctorCheckItem *-- DoctorCheckStatus : status
    DoctorReport *-- DoctorCheckItem : checks
    DoctorReport *-- DoctorVerdict : verdict
    GauntletConfig *-- ArchitectureConfig : architecture
    GauntletConfig *-- CheckpointConfig : checkpoint
    GauntletConfig *-- LayerConfig : layers
    GauntletConfig *-- MultiAgentConfig : multi_agent
    GauntletConfig *-- PathsConfig : paths
    GauntletReport *-- LayerResult : layers
    GlossaryDriftReport *-- DiagnosticFinding : avoid_violations
    GlossaryDriftReport *-- DiagnosticFinding : diagnostics
    LayerDefinition *-- LayerRequirement : requirement
    LayerResult *-- LayerExecutionStatus : status
    LayerResult *-- LayerRequirement : requirement
    MigrationReport *-- MigrationItem : items
    MistralAdapter ..|> HarnessAdapter
    NormalizedToolCall *-- ToolActionType : action_type
    PluginInstallReport *-- DiscoveredHarness : discovered_harnesses
    PluginInstallReport *-- PluginTargetInstallReport : targets
    PluginTargetInstallReport *-- PluginInstallStatus : status
    PolicyDecision *-- DecisionVerdict : verdict
    PolicyDecision *-- EnforcementContext : context
    ReleaseFinding *-- ReleaseFindingCategory : category
    ReleaseReadinessReport *-- ReleaseFinding : diagnostics
    ScaffoldFileReport *-- ScaffoldAction : action
    ScaffoldResult *-- ScaffoldFileReport : files
    SpecReadinessReport *-- DiagnosticFinding : diagnostics
    StackProfile *-- LayerConfig : default_layers
    StructuralMetrics *-- CohesionCluster : cohesion_clusters
    TaskPackageInfo *-- TaskStatus : status
    TopologyEdge *-- EdgeType : edge_type
    TopologyGraph *-- BlastRadiusReport : blast_radius
    TopologyGraph *-- TopologyEdge : edges
    TopologyNode *-- NodeType : node_type
    ValidationIssue *-- ValidationSeverity : severity
    VerificationReport *-- AttestationReport : attestation
    VerificationReport *-- CheckSummary : checks
    VerificationReport *-- DiagnosticFinding : diagnostics
    VerificationReport *-- ExecutionMetadata : execution_metadata
    VerificationReport *-- ExecutionOrigin : execution_origin
    VerificationReport *-- TaskContract : task_contract
    VerificationReport *-- VerificationVerdict : verdict
    VerificationReport *-- WorkspaceState : workspace_state
    WorkspaceState *-- VcsMetadata : vcs
```
