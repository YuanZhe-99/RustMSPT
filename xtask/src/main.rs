//! Repository maintenance commands for RustMSPT.
#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect_markdown(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
    Ok(())
}

fn extract_relative_links(text: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut fence = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let bytes = line.as_bytes();
        let mut i = 0;
        let mut in_code = false;
        while i < bytes.len() {
            if bytes[i] == b'`' {
                in_code = !in_code;
                i += 1;
                continue;
            }
            if !in_code && bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
                let start = i + 2;
                if let Some(end_rel) = line[start..].find(')') {
                    let target = line[start..start + end_rel].trim();
                    let target = target.split('#').next().unwrap_or("").trim();
                    if !target.is_empty()
                        && !target.starts_with("http://")
                        && !target.starts_with("https://")
                        && !target.starts_with("mailto:")
                        && !target.starts_with("file://")
                    {
                        let decoded = target.replace("%20", " ");
                        links.push(decoded);
                    }
                    i = start + end_rel + 1;
                    continue;
                }
            }
            i += 1;
        }
    }
    links
}

fn docs_check(repo_root: &Path) -> Result<(), Box<dyn Error>> {
    let docs_dir = repo_root.join("docs");
    if !docs_dir.is_dir() {
        return Err("docs-check: docs/ directory missing".into());
    }
    let mut files = Vec::new();
    for top in ["README.md", "ROADMAP.md", "AGENTS.md"] {
        let p = repo_root.join(top);
        if p.is_file() {
            files.push(p);
        }
    }
    collect_markdown(&docs_dir, &mut files)?;
    files.sort();
    if files.is_empty() {
        return Err("docs-check: no markdown files found under docs/".into());
    }
    let mut broken = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file)?;
        let parent = file.parent().unwrap_or(&docs_dir);
        for target in extract_relative_links(&text) {
            let resolved = parent.join(&target);
            if !resolved.exists() {
                broken.push(format!(
                    "{} -> {}",
                    file.strip_prefix(repo_root).unwrap_or(file).display(),
                    target
                ));
            }
        }
    }
    if !broken.is_empty() {
        return Err(format!("docs-check: broken links:\n  {}", broken.join("\n  ")).into());
    }
    println!(
        "docs-check: {} markdown files verified (EN + ZH)",
        files.len()
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .ok_or("xtask must sit directly under workspace root")?;
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("docs-check") => docs_check(repo_root),
        Some(other) => Err(format!(
            "unknown xtask command `{other}`; available commands: docs-check"
        )
        .into()),
        None => Err("usage: cargo xtask <docs-check>".into()),
    }
}
