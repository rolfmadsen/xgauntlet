//! Acceptance tests for Task 112:
//! Deterministic Mermaid class diagram sorting & write-if-changed diagram sync.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};
use xgauntlet_core::features::topology::{
    export_feature_mermaid_class_diagram, export_mermaid_class_diagram, scan_workspace_topology,
    sync_workspace_diagrams, EdgeType, MermaidExportOptions, MermaidLevel, NodeType, TopologyEdge,
    TopologyGraph, TopologyNode, TopologyOptions,
};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempWorkspace {
    path: PathBuf,
}

impl TempWorkspace {
    fn new(prefix: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let unique = format!(
            "{}_{}_{}_{}",
            prefix,
            std::process::id(),
            count,
            SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(format!("xgauntlet_topology_det_{unique}"));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn add_domain_models(
    graph: &mut TopologyGraph,
    fields_order: &str,
    variants_order: &str,
    edges_reversed: bool,
) {
    let currency = TopologyNode::new(
        "crate::shared::CurrencyCode",
        "CurrencyCode",
        NodeType::Struct,
        "src/features/shared/models.rs",
    )
    .with_metadata("is_domain_model", "true")
    .with_metadata("fields", "iso: String");

    let invoice = TopologyNode::new(
        "crate::billing::CustomerInvoice",
        "CustomerInvoice",
        NodeType::Struct,
        "src/features/billing/models.rs",
    )
    .with_metadata("is_domain_model", "true")
    .with_metadata("fields", fields_order);

    let status = TopologyNode::new(
        "crate::billing::PaymentStatus",
        "PaymentStatus",
        NodeType::Struct,
        "src/features/billing/models.rs",
    )
    .with_metadata("is_domain_model", "true")
    .with_metadata("is_enum", "true")
    .with_metadata("variants", variants_order);

    let gateway = TopologyNode::new(
        "crate::billing::PaymentGateway",
        "PaymentGateway",
        NodeType::Interface,
        "src/features/billing/models.rs",
    )
    .with_metadata("is_domain_model", "true");

    let stripe = TopologyNode::new(
        "crate::billing::StripeGateway",
        "StripeGateway",
        NodeType::Struct,
        "src/features/billing/models.rs",
    )
    .with_metadata("is_domain_model", "true")
    .with_metadata("fields", "api_key: String");

    let adyen = TopologyNode::new(
        "crate::billing::AdyenGateway",
        "AdyenGateway",
        NodeType::Struct,
        "src/features/billing/models.rs",
    )
    .with_metadata("is_domain_model", "true")
    .with_metadata("fields", "merchant_id: String");

    graph.add_node(currency);
    graph.add_node(invoice);
    graph.add_node(status);
    graph.add_node(gateway);
    graph.add_node(stripe);
    graph.add_node(adyen);

    let mut edges = vec![
        TopologyEdge::new(
            "crate::billing::CustomerInvoice",
            "crate::shared::CurrencyCode",
            EdgeType::DependsOn,
        )
        .with_metadata("field_name", "middle"),
        TopologyEdge::new(
            "crate::billing::CustomerInvoice",
            "crate::billing::PaymentStatus",
            EdgeType::DependsOn,
        )
        .with_metadata("field_name", "status"),
        TopologyEdge::new(
            "crate::billing::StripeGateway",
            "crate::billing::PaymentGateway",
            EdgeType::Implements,
        ),
        TopologyEdge::new(
            "crate::billing::AdyenGateway",
            "crate::billing::PaymentGateway",
            EdgeType::Implements,
        ),
    ];

    if edges_reversed {
        edges.reverse();
    }

    for edge in edges {
        graph.add_edge(edge);
    }
}

fn assert_subsequence_order(haystack: &str, expected_in_order: &[&str], context: &str) {
    let mut last_idx = 0;
    for needle in expected_in_order {
        let rel_idx = haystack[last_idx..].find(needle).unwrap_or_else(|| {
            panic!("Expected '{needle}' after index {last_idx} ({context}) in:\n{haystack}")
        });
        last_idx += rel_idx + needle.len();
    }
}

#[test]
fn test_ac1_mermaid_export_sorts_nodes_fields_variants_and_relations_deterministically() {
    let mut graph_a = TopologyGraph::new();
    add_domain_models(
        &mut graph_a,
        "zeta: String,alpha: u32,middle: CurrencyCode",
        "Settled,Pending,Draft",
        false,
    );

    let mut graph_b = TopologyGraph::new();
    add_domain_models(
        &mut graph_b,
        "middle: CurrencyCode,alpha: u32,zeta: String",
        "Draft,Settled,Pending",
        true,
    );

    let opts = MermaidExportOptions {
        direction: "TB".to_string(),
        level: MermaidLevel::Conceptual,
        domain_only: true,
    };

    let full_a = export_mermaid_class_diagram(&graph_a, &opts);
    let full_b = export_mermaid_class_diagram(&graph_b, &opts);
    assert_eq!(
        full_a, full_b,
        "Full Mermaid output must be byte-for-byte identical regardless of edge/field/variant insertion order"
    );

    let feat_a = export_feature_mermaid_class_diagram(&graph_a, &opts, "billing")
        .expect("billing feature export A");
    let feat_b = export_feature_mermaid_class_diagram(&graph_b, &opts, "billing")
        .expect("billing feature export B");
    assert_eq!(
        feat_a, feat_b,
        "Feature-scoped Mermaid output must be byte-for-byte identical regardless of edge/field/variant insertion order"
    );

    for output in [&full_a, &feat_a] {
        // Alphabetically sorted fields inside CustomerInvoice
        assert_subsequence_order(
            output,
            &["+alpha: u32", "+middle: CurrencyCode", "+zeta: String"],
            "sorted struct fields",
        );

        // Alphabetically sorted enum variants inside PaymentStatus
        assert_subsequence_order(
            output,
            &["Draft", "Pending", "Settled"],
            "sorted enum variants",
        );

        // All relationship lines must be strictly lexicographically sorted
        let rel_lines: Vec<&str> = output
            .lines()
            .filter(|line| line.contains("..|>") || line.contains("*--"))
            .collect();
        assert_eq!(
            rel_lines.len(),
            4,
            "Expected 4 relationship lines in:\n{output}"
        );
        let mut sorted_rel_lines = rel_lines.clone();
        sorted_rel_lines.sort();
        assert_eq!(
            rel_lines, sorted_rel_lines,
            "Relationship lines must be sorted lexicographically"
        );
    }
}

#[test]
fn test_ac1_scan_workspace_topology_emits_deterministic_edges_and_mermaid() {
    let ws = TempWorkspace::new("scan_determinism");

    fs::create_dir_all(ws.path().join("src/features/alpha")).unwrap();
    fs::write(
        ws.path().join("src/features/alpha/models.rs"),
        r#"
pub trait Notifier {
    fn notify(&self);
}

pub struct AlphaPayload {
    pub zebra: String,
    pub alpha: u32,
}

pub enum AlphaKind {
    Zeta,
    Beta,
    Alpha,
}
"#,
    )
    .unwrap();

    fs::create_dir_all(ws.path().join("src/features/beta")).unwrap();
    fs::write(
        ws.path().join("src/features/beta/models.rs"),
        r#"
pub struct BetaDispatcher {
    pub payload: AlphaPayload,
    pub kind: AlphaKind,
}

impl Notifier for BetaDispatcher {
    fn notify(&self) {}
}
"#,
    )
    .unwrap();

    fs::create_dir_all(ws.path().join("src/features/gamma")).unwrap();
    fs::write(
        ws.path().join("src/features/gamma/models.rs"),
        r#"
pub struct GammaAudit {
    pub dispatcher: BetaDispatcher,
    pub payload: AlphaPayload,
}

impl Notifier for GammaAudit {
    fn notify(&self) {}
}
"#,
    )
    .unwrap();

    let scan_opts = TopologyOptions {
        workspace_root: ws.path().to_path_buf(),
        ..Default::default()
    };
    let mermaid_opts = MermaidExportOptions {
        direction: "TB".to_string(),
        level: MermaidLevel::Conceptual,
        domain_only: true,
    };

    let baseline_graph = scan_workspace_topology(&scan_opts).expect("baseline scan");
    let baseline_edges: Vec<(String, String, EdgeType, Option<String>)> = baseline_graph
        .edges
        .iter()
        .map(|e| {
            (
                e.from.clone(),
                e.to.clone(),
                e.edge_type,
                e.metadata.get("field_name").cloned(),
            )
        })
        .collect();
    let baseline_full = export_mermaid_class_diagram(&baseline_graph, &mermaid_opts);
    let baseline_beta =
        export_feature_mermaid_class_diagram(&baseline_graph, &mermaid_opts, "beta")
            .expect("baseline beta mermaid");

    for iteration in 1..=10 {
        let graph = scan_workspace_topology(&scan_opts).expect("repeat scan");
        let edges: Vec<(String, String, EdgeType, Option<String>)> = graph
            .edges
            .iter()
            .map(|e| {
                (
                    e.from.clone(),
                    e.to.clone(),
                    e.edge_type,
                    e.metadata.get("field_name").cloned(),
                )
            })
            .collect();
        let full = export_mermaid_class_diagram(&graph, &mermaid_opts);
        let beta = export_feature_mermaid_class_diagram(&graph, &mermaid_opts, "beta")
            .expect("repeat beta mermaid");

        assert_eq!(
            edges, baseline_edges,
            "Graph edges differed on iteration {iteration}"
        );
        assert_eq!(
            full, baseline_full,
            "Full Mermaid diagram differed on iteration {iteration}"
        );
        assert_eq!(
            beta, baseline_beta,
            "Feature Mermaid diagram differed on iteration {iteration}"
        );
    }
}

#[test]
fn test_ac2_sync_workspace_diagrams_preserves_mtime_when_unchanged_and_updates_on_change() {
    let ws = TempWorkspace::new("write_if_changed");

    fs::create_dir_all(ws.path().join("src/features/billing")).unwrap();
    fs::write(
        ws.path().join("src/features/billing/models.rs"),
        r#"
pub struct CustomerInvoice {
    pub invoice_id: String,
}
"#,
    )
    .unwrap();

    fs::create_dir_all(ws.path().join("src/features/shipping")).unwrap();
    fs::write(
        ws.path().join("src/features/shipping/models.rs"),
        r#"
pub struct FreightParcel {
    pub tracking_id: String,
}
"#,
    )
    .unwrap();

    // 1. Initial sync creates all 4 artifacts
    sync_workspace_diagrams(ws.path(), "architecture.mermaid");

    let arch_mermaid = ws.path().join("architecture.mermaid");
    let arch_md = ws.path().join("architecture.md");
    let billing_md = ws.path().join("docs/architecture/billing.md");
    let shipping_md = ws.path().join("docs/architecture/shipping.md");

    let tracked_files = [&arch_mermaid, &arch_md, &billing_md, &shipping_md];
    for file in tracked_files {
        assert!(file.is_file(), "Expected {} to exist", file.display());
    }

    // Set explicit past mtime on all 4 files and record the filesystem-stored timestamp
    let past = SystemTime::now() - Duration::from_secs(120);
    let mut recorded_past_mtimes = Vec::new();
    for file in tracked_files {
        fs::OpenOptions::new()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(past)
            .unwrap();
        recorded_past_mtimes.push(fs::metadata(file).unwrap().modified().unwrap());
    }

    // 2. Second sync with identical sources must NOT rewrite any file (mtime preserved)
    sync_workspace_diagrams(ws.path(), "architecture.mermaid");

    for (file, expected_mtime) in tracked_files.iter().zip(recorded_past_mtimes.iter()) {
        let current_mtime = fs::metadata(file).unwrap().modified().unwrap();
        assert_eq!(
            current_mtime,
            *expected_mtime,
            "Unchanged file {} must preserve mtime when synced again",
            file.display()
        );
    }

    // 3. Modify ONLY billing/models.rs -> billing/root files update, shipping.md stays untouched
    fs::write(
        ws.path().join("src/features/billing/models.rs"),
        r#"
pub struct CustomerInvoice {
    pub invoice_id: String,
    pub notes: String,
}
"#,
    )
    .unwrap();

    sync_workspace_diagrams(ws.path(), "architecture.mermaid");

    for (idx, file) in [&arch_mermaid, &arch_md, &billing_md].iter().enumerate() {
        let content = fs::read_to_string(file).unwrap();
        assert!(
            content.contains("+notes: String"),
            "Expected updated field '+notes: String' in {}",
            file.display()
        );
        let new_mtime = fs::metadata(file).unwrap().modified().unwrap();
        assert!(
            new_mtime > recorded_past_mtimes[idx],
            "Modified file {} must have newer mtime ({:?} vs {:?})",
            file.display(),
            new_mtime,
            recorded_past_mtimes[idx]
        );
    }

    let shipping_mtime_after = fs::metadata(&shipping_md).unwrap().modified().unwrap();
    assert_eq!(
        shipping_mtime_after, recorded_past_mtimes[3],
        "Unaffected docs/architecture/shipping.md must preserve its original mtime"
    );
}
