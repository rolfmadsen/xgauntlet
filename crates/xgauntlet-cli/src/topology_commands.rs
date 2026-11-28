//! Topology export and Pele browser viewer commands for xGauntlet CLI.

use std::path::Path;

pub fn run_topology_export(
    workspace: &Path,
    format: &str,
    level: &str,
    feature: Option<&str>,
) -> anyhow::Result<()> {
    let options = xgauntlet_core::TopologyOptions {
        workspace_root: workspace.to_path_buf(),
        ..Default::default()
    };
    let graph = xgauntlet_core::scan_workspace_topology(&options)?;
    if format.trim().eq_ignore_ascii_case("json") {
        println!("{}", graph.export_json()?);
        return Ok(());
    }
    let (diagram, _) = render_scoped_mermaid(&graph, level, feature)?;
    println!("{diagram}");
    Ok(())
}

pub fn run_topology_open(
    workspace: &Path,
    feature: Option<&str>,
    level: &str,
    no_browser: bool,
    out: Option<&Path>,
) -> anyhow::Result<()> {
    let options = xgauntlet_core::TopologyOptions {
        workspace_root: workspace.to_path_buf(),
        ..Default::default()
    };
    let graph = xgauntlet_core::scan_workspace_topology(&options)?;
    let (diagram, mermaid_level) = render_scoped_mermaid(&graph, level, feature)?;
    let level_label = if mermaid_level == xgauntlet_core::MermaidLevel::Detailed {
        "Detailed"
    } else {
        "Conceptual"
    };
    let scoped_feat = feature.map(str::trim).filter(|f| !f.is_empty());
    let html_path =
        xgauntlet_core::write_pele_viewer_html(workspace, out, &diagram, scoped_feat, level_label)?;
    println!("🗺️  Pele viewer written to {}", html_path.display());
    if !no_browser {
        xgauntlet_core::open_in_browser(&html_path)?;
    }
    Ok(())
}

fn render_scoped_mermaid(
    graph: &xgauntlet_core::TopologyGraph,
    level: &str,
    feature: Option<&str>,
) -> anyhow::Result<(String, xgauntlet_core::MermaidLevel)> {
    let mermaid_level = parse_mermaid_level(level);
    let export_opts = xgauntlet_core::MermaidExportOptions {
        direction: "TB".to_string(),
        level: mermaid_level,
        domain_only: mermaid_level == xgauntlet_core::MermaidLevel::Conceptual,
    };
    let diagram = match feature.map(str::trim).filter(|f| !f.is_empty()) {
        Some(feat) => {
            xgauntlet_core::export_feature_mermaid_class_diagram(graph, &export_opts, feat)?
        }
        None => xgauntlet_core::export_mermaid_class_diagram(graph, &export_opts),
    };
    Ok((diagram, mermaid_level))
}

fn parse_mermaid_level(level: &str) -> xgauntlet_core::MermaidLevel {
    if level.trim().eq_ignore_ascii_case("detailed") {
        xgauntlet_core::MermaidLevel::Detailed
    } else {
        xgauntlet_core::MermaidLevel::Conceptual
    }
}
