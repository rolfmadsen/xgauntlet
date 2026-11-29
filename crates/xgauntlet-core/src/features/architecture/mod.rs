//! Declarative Architecture Gate & Quality Boundary Enforcement.
//!
//! Enforces file line limits, test file boundaries, explicit exemptions
//! (Ratchet-model), forbidden tokens (e.g. raw styling bypassing Design Tokens),
//! and forbidden cross-boundary module imports.

pub mod boundaries;
pub mod build_rs;
pub mod checker;
pub mod cohesion;
pub mod imports;
pub mod models;
pub mod ratchets;
pub mod sloc;

pub use build_rs::{
    check_rust_build_script_notices, check_rust_build_scripts, detect_unguarded_build_scripts,
};
pub use checker::run_architecture_check;
pub use cohesion::analyze_file_structure;
pub use models::{
    ArchitectureConfig, ArchitectureExemption, ArchitectureFinding, ArchitectureFindingCategory,
    ArchitectureReport, CohesionCluster, StructuralMetrics,
};
