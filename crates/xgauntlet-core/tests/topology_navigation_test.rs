//! Acceptance tests for Task 131: Polyglot Topology Navigation
//! (Path-Unique Graph, Polyglot Import Resolution, Line Spans, Find & Outline).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xgauntlet_core::features::topology::{
    build_outline, calculate_blast_radius, export_mermaid_class_diagram, find_symbols,
    render_find_report, render_outline_report, scan_workspace_topology, EdgeType,
    MermaidExportOptions, MermaidLevel, NodeType, TopologyOptions,
};

static TEST_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let count = TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let unique = format!(
            "{}_{}_{}_{}",
            prefix,
            std::process::id(),
            count,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(format!("xgauntlet_topo_nav_{}", unique));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn write_file(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(full, content).unwrap();
}

fn find_xgauntlet_binary() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root = manifest_dir.parent().unwrap().parent().unwrap();
    for candidate in [
        workspace_root.join("target/debug/xgauntlet"),
        workspace_root.join("target/debug/xgauntlet.exe"),
        workspace_root.join("target/release/xgauntlet"),
        workspace_root.join("target/release/xgauntlet.exe"),
    ] {
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from("xgauntlet")
}

fn build_polyglot_fixture(ws: &Path) {
    // --- Rust ---
    write_file(
        ws,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    write_file(
        ws,
        "src/lib.rs",
        "pub mod features;\n\npub fn root_fn() -> i32 {\n    1\n}\n",
    );
    write_file(
        ws,
        "src/features/mod.rs",
        "pub mod alpha;\npub mod beta;\npub mod gamma;\n",
    );
    write_file(
        ws,
        "src/features/alpha/mod.rs",
        "pub mod models;\npub use models::AlphaModel;\n\npub fn alpha_entry() {\n    let _ = 1;\n}\n",
    );
    write_file(
        ws,
        "src/features/alpha/models.rs",
        "use std::fmt;\n\npub trait Scorable {\n    fn score(&self) -> u32;\n}\n\npub struct AlphaModel {\n    pub name: String,\n}\n\npub enum AlphaState {\n    Idle,\n    Active,\n}\n\nimpl Scorable for AlphaModel {\n    fn score(&self) -> u32 {\n        42\n    }\n}\n\nimpl fmt::Display for AlphaModel {\n    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {\n        write!(f, \"{}\", self.name)\n    }\n}\n\nimpl fmt::Display for AlphaState {\n    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {\n        write!(f, \"state\")\n    }\n}\n\npub fn compute_score(model: &AlphaModel) -> u32 {\n    model.name.len() as u32\n}\n",
    );
    write_file(ws, "src/features/beta/mod.rs", "pub mod models;\n");
    write_file(
        ws,
        "src/features/beta/models.rs",
        "use crate::features::alpha::models::{\n    AlphaModel,\n    compute_score,\n};\n\npub struct BetaModel {\n    pub alpha: AlphaModel,\n}\n\npub fn beta_run(m: &BetaModel) -> u32 {\n    compute_score(&m.alpha)\n}\n",
    );
    write_file(
        ws,
        "src/features/gamma/mod.rs",
        "use super::alpha::models::AlphaModel;\nuse self::helper::wrap;\nmod helper;\n\npub fn gamma_run(a: &AlphaModel) -> usize {\n    wrap(a.name.len())\n}\n",
    );
    write_file(
        ws,
        "src/features/gamma/helper.rs",
        "pub fn wrap(n: usize) -> usize {\n    n + 1\n}\n",
    );

    // --- TypeScript / JavaScript ---
    write_file(
        ws,
        "web/package.json",
        "{\"name\": \"web\", \"version\": \"1.0.0\"}\n",
    );
    write_file(
        ws,
        "web/src/a/index.ts",
        "export interface Item {\n  id: string;\n}\n\nexport function makeItem(id: string): Item {\n  return { id };\n}\n",
    );
    write_file(
        ws,
        "web/src/a/state.ts",
        "export class Store {\n  value = 0;\n}\n\nexport const readStore = (s: Store): number => {\n  return s.value;\n};\n",
    );
    write_file(
        ws,
        "web/src/b/index.ts",
        "import {\n  makeItem,\n} from \"../a\";\nimport { Store } from \"./state\";\n\nexport function runWeb() {\n  const s = new Store();\n  return [makeItem(\"1\"), s];\n}\n",
    );
    write_file(
        ws,
        "web/src/b/state.ts",
        "export class Store {\n  active = true;\n}\n",
    );

    // --- Python ---
    write_file(ws, "py/pkg_a/__init__.py", "from .models import Item\n");
    write_file(
        ws,
        "py/pkg_a/models.py",
        "class Item:\n    def __init__(self, name):\n        self.name = name\n\nasync def load_item(name):\n    return Item(name)\n",
    );
    write_file(ws, "py/pkg_b/__init__.py", "");
    write_file(
        ws,
        "py/pkg_b/models.py",
        "from pkg_a.models import Item\n\ndef build():\n    return Item('ok')\n",
    );

    // --- Go ---
    write_file(ws, "goapp/go.mod", "module example.com/goapp\n\ngo 1.22\n");
    write_file(
        ws,
        "goapp/pkg_a/handler.go",
        "package pkg_a\n\ntype Service struct {\n    Name string\n}\n\ntype Runner interface {\n    Run() error\n}\n\nfunc (s *Service) Handle() string {\n    return s.Name\n}\n",
    );
    write_file(
        ws,
        "goapp/pkg_b/handler.go",
        "package pkg_b\n\nimport (\n    \"fmt\"\n    \"example.com/goapp/pkg_a\"\n)\n\nfunc Invoke(s *pkg_a.Service) {\n    fmt.Println(s.Handle())\n}\n",
    );

    // --- Java ---
    write_file(
        ws,
        "java/src/com/acme/a/Service.java",
        "package com.acme.a;\n\npublic interface Greeter {\n    String greet();\n}\n\npublic class Service implements Greeter {\n    public String greet() {\n        return \"hi\";\n    }\n}\n",
    );
    write_file(
        ws,
        "java/src/com/acme/b/Service.java",
        "package com.acme.b;\n\nimport com.acme.a.Service;\n\npublic class Consumer {\n    public String run() {\n        return new Service().greet();\n    }\n}\n",
    );
}

#[test]
fn test_ac1_path_unique_module_ids_across_all_five_languages() {
    let temp = TempDir::new("ac1_unique_ids");
    let ws = temp.path();
    build_polyglot_fixture(ws);

    let graph = scan_workspace_topology(&TopologyOptions {
        workspace_root: ws.to_path_buf(),
        ..Default::default()
    })
    .expect("scan must succeed");

    let expected_modules = [
        "src/lib.rs",
        "src/features/mod.rs",
        "src/features/alpha/mod.rs",
        "src/features/alpha/models.rs",
        "src/features/beta/mod.rs",
        "src/features/beta/models.rs",
        "src/features/gamma/mod.rs",
        "src/features/gamma/helper.rs",
        "web/src/a/index.ts",
        "web/src/a/state.ts",
        "web/src/b/index.ts",
        "web/src/b/state.ts",
        "py/pkg_a/__init__.py",
        "py/pkg_a/models.py",
        "py/pkg_b/__init__.py",
        "py/pkg_b/models.py",
        "goapp/pkg_a/handler.go",
        "goapp/pkg_b/handler.go",
        "java/src/com/acme/a/Service.java",
        "java/src/com/acme/b/Service.java",
    ];

    for rel in expected_modules {
        let node = graph
            .get_node(rel)
            .unwrap_or_else(|| panic!("expected path-unique module node '{rel}' in graph"));
        assert_eq!(node.path, rel);
    }
}

#[test]
fn test_ac2_polyglot_import_resolution_and_path_blast_radius() {
    let temp = TempDir::new("ac2_imports");
    let ws = temp.path();
    build_polyglot_fixture(ws);

    let graph = scan_workspace_topology(&TopologyOptions {
        workspace_root: ws.to_path_buf(),
        ..Default::default()
    })
    .expect("scan must succeed");

    // No dangling internal import edges
    let broken_imports: Vec<_> = graph
        .edges
        .iter()
        .filter(|e| e.edge_type == EdgeType::Imports && !graph.nodes.contains_key(&e.to))
        .collect();
    assert!(
        broken_imports.is_empty(),
        "expected 0 broken internal import edges, found: {broken_imports:?}"
    );

    let has_import = |from: &str, to: &str| {
        graph
            .edges
            .iter()
            .any(|e| e.edge_type == EdgeType::Imports && e.from == from && e.to == to)
    };

    // Rust imports (mod, use crate::, use super::, use self::)
    assert!(has_import(
        "src/features/beta/models.rs",
        "src/features/alpha/models.rs"
    ));
    assert!(has_import(
        "src/features/gamma/mod.rs",
        "src/features/alpha/models.rs"
    ));
    assert!(has_import(
        "src/features/gamma/mod.rs",
        "src/features/gamma/helper.rs"
    ));
    // TS/JS relative & index imports
    assert!(has_import("web/src/b/index.ts", "web/src/a/index.ts"));
    assert!(has_import("web/src/b/index.ts", "web/src/b/state.ts"));
    // Python relative & package imports
    assert!(has_import("py/pkg_a/__init__.py", "py/pkg_a/models.py"));
    assert!(has_import("py/pkg_b/models.py", "py/pkg_a/models.py"));
    // Go module import
    assert!(has_import(
        "goapp/pkg_b/handler.go",
        "goapp/pkg_a/handler.go"
    ));
    // Java internal package import
    assert!(has_import(
        "java/src/com/acme/b/Service.java",
        "java/src/com/acme/a/Service.java"
    ));

    // Directory blast-radius excludes siblings inside target directory itself
    let dir_blast = calculate_blast_radius(&graph, "src/features/alpha", None)
        .expect("directory blast radius must resolve");
    assert!(dir_blast
        .affected_nodes
        .contains(&"src/features/beta/models.rs".to_string()));
    assert!(dir_blast
        .affected_nodes
        .contains(&"src/features/gamma/mod.rs".to_string()));
    assert!(!dir_blast
        .affected_nodes
        .contains(&"src/features/alpha/mod.rs".to_string()));
    assert!(!dir_blast
        .affected_nodes
        .contains(&"src/features/alpha/models.rs".to_string()));

    let file_blast = calculate_blast_radius(&graph, "src/features/alpha/models.rs", None)
        .expect("file blast radius must resolve");
    assert!(file_blast
        .affected_nodes
        .contains(&"src/features/beta/models.rs".to_string()));
    assert!(file_blast
        .affected_nodes
        .contains(&"src/features/gamma/mod.rs".to_string()));
}

#[test]
fn test_ac3_line_spans_signatures_and_duplicate_methods_all_five_languages() {
    let temp = TempDir::new("ac3_spans");
    let ws = temp.path();
    build_polyglot_fixture(ws);

    let graph = scan_workspace_topology(&TopologyOptions {
        workspace_root: ws.to_path_buf(),
        ..Default::default()
    })
    .expect("scan must succeed");

    let find_in = |path: &str, name: &str| {
        graph
            .nodes
            .values()
            .filter(|n| n.path == path && n.name == name && n.node_type != NodeType::Module)
            .collect::<Vec<_>>()
    };

    // Rust duplicate `fn fmt` methods preserved with distinct spans
    let fmts = find_in("src/features/alpha/models.rs", "fmt");
    assert_eq!(fmts.len(), 2, "both Display::fmt impls must be preserved");
    for f in &fmts {
        assert!(f.start_line.is_some() && f.end_line.is_some());
        assert!(f.end_line.unwrap() >= f.start_line.unwrap());
        assert!(f.signature.as_deref().unwrap_or("").contains("fn fmt"));
    }

    let compute = find_in("src/features/alpha/models.rs", "compute_score");
    assert_eq!(compute.len(), 1);
    assert_eq!(compute[0].start_line, Some(34));
    assert_eq!(compute[0].end_line, Some(36));

    // TypeScript interface, class, arrow function
    let make_item = find_in("web/src/a/index.ts", "makeItem");
    assert_eq!(make_item.len(), 1);
    assert_eq!(make_item[0].start_line, Some(5));
    assert_eq!(make_item[0].end_line, Some(7));

    let read_store = find_in("web/src/a/state.ts", "readStore");
    assert_eq!(read_store.len(), 1);
    assert_eq!(read_store[0].start_line, Some(5));
    assert_eq!(read_store[0].end_line, Some(7));

    // Python class & async def with indent-based end_line
    let py_item = find_in("py/pkg_a/models.py", "Item");
    assert_eq!(py_item.len(), 1);
    assert_eq!(py_item[0].start_line, Some(1));
    assert_eq!(py_item[0].end_line, Some(3));

    let py_async = find_in("py/pkg_a/models.py", "load_item");
    assert_eq!(py_async.len(), 1);
    assert_eq!(py_async[0].start_line, Some(5));
    assert_eq!(py_async[0].end_line, Some(6));

    // Go struct, interface, method with receiver
    let go_handle = find_in("goapp/pkg_a/handler.go", "Handle");
    assert_eq!(go_handle.len(), 1);
    assert_eq!(go_handle[0].start_line, Some(11));
    assert_eq!(go_handle[0].end_line, Some(13));
    assert!(go_handle[0]
        .signature
        .as_deref()
        .unwrap_or("")
        .contains("func (s *Service) Handle"));

    let go_runner = find_in("goapp/pkg_a/handler.go", "Runner");
    assert_eq!(go_runner.len(), 1);
    assert_eq!(go_runner[0].node_type, NodeType::Interface);

    // Java interface, class, method
    let java_greet = find_in("java/src/com/acme/a/Service.java", "greet");
    assert!(!java_greet.is_empty());
    assert!(java_greet
        .iter()
        .any(|n| n.start_line == Some(8) && n.end_line == Some(10)));
}

#[test]
fn test_ac4_find_outline_api_and_cli_commands() {
    let temp = TempDir::new("ac4_cli");
    let ws = temp.path();
    build_polyglot_fixture(ws);

    let graph = scan_workspace_topology(&TopologyOptions {
        workspace_root: ws.to_path_buf(),
        ..Default::default()
    })
    .expect("scan must succeed");

    // API: find_symbols
    let find_rep = find_symbols(&graph, ws, "AlphaModel");
    assert_eq!(find_rep.total_matches, 1);
    let m = &find_rep.matches[0];
    assert_eq!(m.path, "src/features/alpha/models.rs");
    assert_eq!(m.start_line, Some(7));
    assert_eq!(m.end_line, Some(9));
    assert_eq!(m.line_count, Some(3));
    assert!(m
        .referencing_files
        .contains(&"src/features/beta/models.rs".to_string()));
    assert!(m
        .referencing_files
        .contains(&"src/features/gamma/mod.rs".to_string()));
    assert!(!m
        .referencing_files
        .contains(&"src/features/alpha/models.rs".to_string()));

    let rendered_find = render_find_report(&find_rep);
    assert!(rendered_find.contains("src/features/alpha/models.rs:7-9"));
    assert!(rendered_find.contains("src/features/beta/models.rs"));

    // API: build_outline (file & directory)
    let file_outline =
        build_outline(&graph, "src/features/alpha/models.rs").expect("file outline must succeed");
    assert_eq!(file_outline.files.len(), 1);
    let line_starts: Vec<_> = file_outline.files[0]
        .entries
        .iter()
        .filter_map(|e| e.start_line)
        .collect();
    let mut sorted_starts = line_starts.clone();
    sorted_starts.sort();
    assert_eq!(line_starts, sorted_starts, "outline must be line-sorted");

    let dir_outline =
        build_outline(&graph, "src/features/alpha").expect("dir outline must succeed");
    assert_eq!(dir_outline.files.len(), 2);
    let rendered_outline = render_outline_report(&dir_outline);
    assert!(rendered_outline.contains("compute_score"));
    assert!(!rendered_outline.contains("write!(f"));

    // CLI: find, outline, blast-radius
    let bin = find_xgauntlet_binary();

    let find_cli = Command::new(&bin)
        .args(["topology", "find", "compute_score", "--workspace"])
        .arg(ws)
        .arg("--json")
        .output()
        .expect("run topology find");
    assert!(
        find_cli.status.success(),
        "topology find failed: {}",
        String::from_utf8_lossy(&find_cli.stderr)
    );
    let find_json = String::from_utf8_lossy(&find_cli.stdout);
    assert!(find_json.contains("src/features/alpha/models.rs"));
    assert!(find_json.contains("src/features/beta/models.rs"));

    let outline_cli = Command::new(&bin)
        .args([
            "topology",
            "outline",
            "src/features/alpha/models.rs",
            "--workspace",
        ])
        .arg(ws)
        .output()
        .expect("run topology outline");
    assert!(
        outline_cli.status.success(),
        "topology outline failed: {}",
        String::from_utf8_lossy(&outline_cli.stderr)
    );
    let outline_txt = String::from_utf8_lossy(&outline_cli.stdout);
    assert!(outline_txt.contains("AlphaModel"));
    assert!(outline_txt.contains("L34-36"));

    let blast_cli = Command::new(&bin)
        .args([
            "topology",
            "blast-radius",
            "src/features/alpha",
            "--workspace",
        ])
        .arg(ws)
        .arg("--json")
        .output()
        .expect("run topology blast-radius");
    assert!(
        blast_cli.status.success(),
        "topology blast-radius failed: {}",
        String::from_utf8_lossy(&blast_cli.stderr)
    );
    let blast_json = String::from_utf8_lossy(&blast_cli.stdout);
    assert!(blast_json.contains("src/features/beta/models.rs"));
    assert!(blast_json.contains("src/features/gamma/mod.rs"));
}

#[test]
fn test_ac5_agent_rules_and_skills_reference_topology_navigation() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().unwrap().parent().unwrap();

    for rel in [
        ".agents/plugins/xgauntlet/rules/AGENTS.md",
        ".agents/plugins/xgauntlet/skills/spec/SKILL.md",
        ".agents/plugins/xgauntlet/skills/tdd/SKILL.md",
        ".agents/plugins/xgauntlet/skills/diagnose/SKILL.md",
    ] {
        let content = fs::read_to_string(repo_root.join(rel))
            .unwrap_or_else(|e| panic!("failed to read {rel}: {e}"));
        assert!(
            content.contains("xgauntlet topology outline"),
            "{rel} must reference `xgauntlet topology outline`"
        );
        assert!(
            content.contains("xgauntlet topology find"),
            "{rel} must reference `xgauntlet topology find`"
        );
        assert!(
            content.contains("xgauntlet topology blast-radius"),
            "{rel} must reference `xgauntlet topology blast-radius`"
        );
    }
}

#[test]
fn test_ac6_mermaid_export_remains_deterministic_with_relations() {
    let temp = TempDir::new("ac6_mermaid");
    let ws = temp.path();
    build_polyglot_fixture(ws);

    let opts = TopologyOptions {
        workspace_root: ws.to_path_buf(),
        ..Default::default()
    };
    let mermaid_opts = MermaidExportOptions {
        direction: "TB".to_string(),
        level: MermaidLevel::Conceptual,
        domain_only: true,
    };

    let g1 = scan_workspace_topology(&opts).unwrap();
    let g2 = scan_workspace_topology(&opts).unwrap();
    let m1 = export_mermaid_class_diagram(&g1, &mermaid_opts);
    let m2 = export_mermaid_class_diagram(&g2, &mermaid_opts);
    assert_eq!(m1, m2, "mermaid export must remain 100% deterministic");
    assert!(m1.contains("AlphaModel ..|> Scorable"));
    assert!(m1.contains("BetaModel *-- AlphaModel : alpha"));
}
