//! Shared helpers: run the Quire CLI over this module's fixture corpus.
//!
//! `QUIRE` names the Quire CLI and `MODULES_DIR` the installed upstream
//! modules (one directory per module); both default to what `make modules`
//! installs under `tools/`. This module loads from its own package directory.
//!
//! The corpus is one repository, `example-org/example-kb`, unless
//! `tests/fixtures/repos.txt` names its members, one `<org>/<repo>=<subdir>`
//! per line, so `ix://` links resolve between them.

#![allow(dead_code)]

pub mod consumer;
pub mod docx;
pub mod flow;
pub mod fsl;
pub mod monitoring;
pub mod session;
pub mod shipped;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const ALLOWED: [&str; 2] = [
    "[archetype-matches-nothing]",
    "[unowned-quality-characteristic]",
];

/// The object types this module exports, in the order of its manifest (FR-003).
pub const OBJECT_TYPES: [&str; 39] = [
    "auth_flow",
    "authorization_policy",
    "permission",
    "scope",
    "role",
    "secret",
    "encryption_key",
    "session_config",
    "data_classification",
    "class_reclassification",
    "trust_boundary",
    "audit_event",
    "csrf_token",
    "cors_policy",
    "password_policy",
    "mfa_method",
    "jwt_claim",
    "threat",
    "control",
    "risk",
    "vulnerability",
    "anomaly",
    "asset",
    "attack_surface",
    "policy",
    "audit_finding",
    "soup_record",
    "scope_exclusion",
    "threat_model",
    "processing_activity",
    "dpia",
    "asset_categorisation",
    "security_zone",
    "security_conduit",
    "security_responsibility",
    "patch_source",
    "patch_evaluation",
    "patch_decision",
    "vulnerability_assessment",
];

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn fixtures() -> PathBuf {
    root().join("tests").join("fixtures")
}

/// The npm package name without its scope, such as `spec-objects-security`.
pub fn own_name() -> String {
    let package = fs::read_to_string(root().join("package.json")).expect("package.json");
    let start = package.find("\"@agent-ix/").expect("package name") + "\"@agent-ix/".len();
    let end = start + package[start..].find('"').expect("package name end");
    package[start..end].to_string()
}

pub fn quire() -> PathBuf {
    env::var_os("QUIRE").map_or_else(|| root().join("tools/quire-cli/bin/quire"), PathBuf::from)
}

/// The Quoin that `make modules` installs, or the one that `QUOIN` names.
pub fn quoin() -> PathBuf {
    env::var_os("QUOIN")
        .filter(|path| !path.is_empty())
        .map_or_else(
            || root().join("tools/node_modules/.bin/quoin"),
            PathBuf::from,
        )
}

/// Modules that `make modules` installs for a use beside this module. The
/// manifest names no dependency on them.
const COMPANIONS: [&str; 2] = ["spec-objects-business", "spec-objects-governance"];

/// `--module` arguments for this module and the modules it depends on.
pub fn module_args() -> Vec<String> {
    module_args_where(|name| !COMPANIONS.contains(&name))
}

/// [`module_args`] and the modules of [`COMPANIONS`].
pub fn module_args_with_companions() -> Vec<String> {
    module_args_where(|_| true)
}

fn module_args_where(loads: impl Fn(&str) -> bool) -> Vec<String> {
    let dir = env::var_os("MODULES_DIR").map_or_else(
        || root().join("tools/node_modules/@agent-ix"),
        PathBuf::from,
    );
    let own = own_name();
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", dir.display()))
        .map(|entry| {
            entry
                .expect("module entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.starts_with("spec-") && *name != own && loads(name))
        .collect();
    names.sort();
    let mut args = Vec::new();
    for name in names {
        args.push("--module".to_string());
        args.push(dir.join(name).display().to_string());
    }
    args.push("--module".to_string());
    args.push(root().join(own.replace('-', "_")).display().to_string());
    args
}

/// `(org/repo, subdir)` pairs; one member at the corpus root by default.
pub fn members() -> Vec<(String, String)> {
    let Ok(text) = fs::read_to_string(fixtures().join("repos.txt")) else {
        return vec![("example-org/example-kb".into(), ".".into())];
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (repo, dir) = line
                .split_once('=')
                .expect("repos.txt: <org>/<repo>=<subdir>");
            (repo.to_string(), dir.to_string())
        })
        .collect()
}

pub struct Outcome {
    pub success: bool,
    pub lines: Vec<String>,
}

pub fn validate(corpus: &Path) -> Outcome {
    validate_members(corpus, &members())
}

/// Validate the `(org/repo, subdir)` members of `corpus` as one bundle.
pub fn validate_members(corpus: &Path, members: &[(String, String)]) -> Outcome {
    let mut command = Command::new(quire());
    command
        .args(["validate", "--okf", "--strict"])
        .args(module_args());
    for (repo, dir) in members {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Outcome {
        success: output.status.success(),
        lines: text.lines().map(str::to_string).collect(),
    }
}

/// Findings about the corpus, leaving out the allowed bundle-level ones.
pub fn corpus_findings(lines: &[String], corpus: &Path) -> Vec<String> {
    let corpus = corpus.display().to_string();
    lines
        .iter()
        .filter(|line| line.contains(&corpus))
        .filter(|line| !ALLOWED.iter().any(|tag| line.trim_end().ends_with(tag)))
        .cloned()
        .collect()
}

/// Every file under `dir`, relative to it.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(&next).expect("read dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path.strip_prefix(dir).expect("relative").to_path_buf());
            }
        }
    }
    out.sort();
    out
}

pub fn copy_tree(from: &Path, to: &Path) {
    for path in files(from) {
        let target = to.join(&path);
        fs::create_dir_all(target.parent().expect("parent")).expect("create dir");
        fs::copy(from.join(&path), target).expect("copy");
    }
}

pub fn scratch(name: &str) -> PathBuf {
    // Two tests of one process may ask for the same name.
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = env::temp_dir().join(format!(
        "{}-{name}-{}-{}",
        own_name(),
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

/// The typed record Quire extracts from one corpus document, as JSON.
pub fn extract_semantic(corpus: &Path, document: &str) -> serde_json::Value {
    extract_document(corpus, document)["semantic"].take()
}

/// The typed record of one document of the `members` of `corpus`, as JSON.
pub fn extract_semantic_members(
    corpus: &Path,
    document: &str,
    members: &[(String, String)],
) -> serde_json::Value {
    extract_document_members(corpus, document, members)["semantic"].take()
}

/// The complete Quire extraction report for one corpus document, as JSON.
pub fn extract_document(corpus: &Path, document: &str) -> serde_json::Value {
    extract_document_members(corpus, document, &members())
}

fn extract_document_members(
    corpus: &Path,
    document: &str,
    members: &[(String, String)],
) -> serde_json::Value {
    let output = run_extract_members(corpus, document, members);
    assert!(
        output.status.success(),
        "quire extract {document} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("quire extract prints JSON")
}

/// What `quire extract --semantic` does with one corpus document, refused or not.
pub fn run_extract(corpus: &Path, document: &str) -> Output {
    run_extract_members(corpus, document, &members())
}

fn run_extract_members(corpus: &Path, document: &str, members: &[(String, String)]) -> Output {
    let mut command = Command::new(quire());
    command
        .args(["--diagnostics-format", "json", "extract"])
        .arg(corpus.join(document))
        .arg("--semantic")
        .args(module_args());
    for (repo, dir) in members {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", corpus.join(dir).display()));
    }
    command.output().expect("run quire extract")
}
