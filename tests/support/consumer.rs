//! Runs the package consumer: the program that evaluates the source profile of
//! a repository and writes and exports a submission package (FR-070).
//!
//! `PACKAGE_CONSUMER` names it. `PANDOC`, `ENGINEERING_ASSURANCE` and `MMDR` name
//! the programs of the DOCX export. `make consumer-acceptance` checks the four.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

use super::{module_args_with_companions, quire, quoin};

/// The oldest package consumer that has the commands these tests call.
const OLDEST: [u32; 3] = [0, 2, 0];

/// The origin of the scratch repository, which gives its documents their
/// `ix://example-org/security-kb/` identity.
const ORIGIN: &str = "https://github.com/example-org/security-kb.git";

fn named(variable: &str) -> PathBuf {
    let path = env::var_os(variable)
        .filter(|path| !path.is_empty())
        .unwrap_or_else(|| panic!("{variable} is not set; run `make consumer-acceptance`"));
    let path = PathBuf::from(path);
    assert!(path.is_absolute(), "{variable} must be an absolute path");
    path
}

pub fn pandoc() -> PathBuf {
    named("PANDOC")
}

pub fn engineering_assurance() -> PathBuf {
    named("ENGINEERING_ASSURANCE")
}

/// The Mermaid converter. The export tools find it by its file name.
pub fn mmdr() -> PathBuf {
    let path = named("MMDR");
    assert_eq!(
        path.file_name().and_then(|name| name.to_str()),
        Some("mmdr"),
        "MMDR must name a file called mmdr"
    );
    path
}

/// The `major.minor.patch` that starts one word of `text`.
fn version(text: &str) -> Option<[u32; 3]> {
    text.split_whitespace().find_map(|word| {
        let release = word.split(['-', '+']).next()?;
        let mut parts = release.trim_start_matches('v').split('.');
        let version = [
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
            parts.next()?.parse().ok()?,
        ];
        parts.next().is_none().then_some(version)
    })
}

/// Refuses the version text of a package consumer that is too old.
pub fn check_version(text: &str) -> Result<(), String> {
    match version(text) {
        Some(found) if found >= OLDEST => Ok(()),
        _ => Err(format!(
            "PACKAGE_CONSUMER must be 0.2.0 or later; its version is {:?}",
            text.trim()
        )),
    }
}

/// The package consumer, once its version is checked.
pub fn package_consumer() -> PathBuf {
    let path = named("PACKAGE_CONSUMER");
    let output = Command::new(&path)
        .arg("--version")
        .output()
        .unwrap_or_else(|error| panic!("PACKAGE_CONSUMER {}: {error}", path.display()));
    if let Err(message) = check_version(&String::from_utf8_lossy(&output.stdout)) {
        panic!("{message}");
    }
    path
}

pub fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

pub fn succeed(command: &mut Command) -> Output {
    exits(command, 0)
}

/// Runs `command` and returns its output when it exits with `code`.
pub fn exits(command: &mut Command, code: i32) -> Output {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{command:?}: {error}"));
    assert_eq!(
        output.status.code(),
        Some(code),
        "{command:?}: {}",
        text(&output)
    );
    output
}

/// A home with this module and the modules it needs, and a repository in it.
pub struct Workspace {
    consumer: PathBuf,
    home: PathBuf,
    pub repository: PathBuf,
    pub modules: Vec<String>,
}

impl Workspace {
    /// Installs the modules with Quoin into an empty home under `work`, and
    /// makes `repository` a Git repository with what `files` puts there.
    pub fn new(work: &Path, files: impl FnOnce(&Path)) -> Self {
        Self::new_with_modules(work, module_args_with_companions(), files)
    }

    /// Same as [`Self::new`] with an explicit set of installed modules.
    pub fn new_with_modules(work: &Path, modules: Vec<String>, files: impl FnOnce(&Path)) -> Self {
        let workspace = Self {
            consumer: package_consumer(),
            home: work.join("home"),
            repository: work.join("repository"),
            modules,
        };
        fs::create_dir_all(&workspace.home).expect("create the home");
        fs::create_dir_all(workspace.repository.join(".ix")).expect("create the repository");
        // The artifact modules hold the contracts that the others import, and
        // Governance imports this module.
        let mut roots: Vec<&String> = workspace.modules.iter().skip(1).step_by(2).collect();
        roots.sort_by_key(|root| {
            if root.contains("spec-artifacts-") {
                0
            } else if root.ends_with("spec-objects-governance") {
                2
            } else {
                1
            }
        });
        for root in roots {
            succeed(
                workspace
                    .isolated(&quoin())
                    .args(["module", "install"])
                    .arg(format!("path:{root}")),
            );
        }
        files(&workspace.repository);
        workspace.git(&["init", "--quiet"]);
        workspace.git(&["remote", "add", "origin", ORIGIN]);
        workspace.commit("Add the records");
        workspace
    }

    /// Initializes the fixture repository before installing a module list
    /// derived from its committed fixture files.
    pub fn new_with_module_setup(
        work: &Path,
        files: impl FnOnce(&Path),
        modules: impl FnOnce(&Path) -> Vec<String>,
    ) -> Self {
        let mut workspace = Self {
            consumer: package_consumer(),
            home: work.join("home"),
            repository: work.join("repository"),
            modules: Vec::new(),
        };
        fs::create_dir_all(&workspace.home).expect("create the home");
        fs::create_dir_all(workspace.repository.join(".ix")).expect("create the repository");
        files(&workspace.repository);
        workspace.git(&["init", "--quiet"]);
        workspace.git(&["remote", "add", "origin", ORIGIN]);
        workspace.commit("Add the records");
        workspace.modules = modules(&workspace.repository);

        let mut roots: Vec<&String> = workspace.modules.iter().skip(1).step_by(2).collect();
        roots.sort_by_key(|root| {
            if root.contains("spec-artifacts-") {
                0
            } else if root.ends_with("spec-objects-governance") {
                2
            } else {
                1
            }
        });
        for root in roots {
            succeed(
                workspace
                    .isolated(&quoin())
                    .args(["module", "install"])
                    .arg(format!("path:{root}")),
            );
        }
        workspace
    }

    fn isolated(&self, program: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .current_dir(&self.repository)
            .env("HOME", &self.home)
            .env("IX_HOME", self.home.join(".ix"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env_remove("IX_CONFIG_ROOT")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE");
        command
    }

    fn git(&self, arguments: &[&str]) {
        succeed(
            self.isolated(Path::new("git"))
                .args(["-c", "user.name=Example"])
                .args(["-c", "user.email=example@example.invalid"])
                .args(arguments),
        );
    }

    pub fn commit(&self, message: &str) {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--message", message]);
    }

    /// The package consumer in the repository.
    pub fn consumer(&self) -> Command {
        self.isolated(&self.consumer)
    }

    /// Selects a source profile and returns its evaluation and the file with it.
    pub fn evaluate(&self, selection: &str) -> (Value, PathBuf) {
        fs::write(self.repository.join(".ix/source-profile.yaml"), selection)
            .expect("select the source profile");
        let output = succeed(self.consumer().args(["profile", "evaluate"]));
        let path = self.repository.join("applicability.json");
        fs::write(&path, &output.stdout).expect("write the evaluation");
        let report = serde_json::from_slice(&output.stdout).expect("evaluation JSON");
        (report, path)
    }

    /// `generate` or `export` of the package of `profile` in `package/`.
    pub fn submission(&self, action: &str, profile: &str, applicability: &Path) -> Command {
        let mut command = self.consumer();
        command
            .args([action, "--submission", profile, "--version", "1.0"])
            .arg("--applicability")
            .arg(applicability)
            .args(&self.modules)
            .args(["--out", "package", "--json"]);
        command
    }

    /// Generates the package of `profile` and returns the report and the text
    /// of the index. Generation exits 1, because the package has gaps.
    pub fn generate(&self, profile: &str, applicability: &Path) -> (Value, String) {
        let output = exits(&mut self.submission("generate", profile, applicability), 1);
        let report = serde_json::from_slice(&output.stdout).expect("generation JSON");
        let index = fs::read_to_string(self.repository.join("package/DOS-PKG.md"))
            .expect("read the package index");
        (report, index)
    }

    /// Commits the generated documents and exports the package as DOCX. The
    /// export exits 1, because the package has gaps.
    pub fn export(&self, profile: &str, applicability: &Path) -> Value {
        self.commit("Add the submission package");
        let docx = self.repository.join("package.docx");
        let mut path = vec![
            pandoc().parent().expect("Pandoc directory").to_owned(),
            engineering_assurance()
                .parent()
                .expect("Engineering Assurance directory")
                .to_owned(),
            mmdr().parent().expect("mmdr directory").to_owned(),
        ];
        path.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
        exits(
            self.submission("export", profile, applicability)
                .env("PATH", env::join_paths(path).expect("search path"))
                .args(["--to", "docx", "--output"])
                .arg(&docx)
                .arg("--quire")
                .arg(quire())
                .arg("--engineering-assurance")
                .arg(engineering_assurance()),
            1,
        );
        super::docx::read(&docx)
    }
}

/// The document `id` of a generation report.
pub fn document<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["documents"]
        .as_array()
        .and_then(|documents| documents.iter().find(|document| document["id"] == id))
        .unwrap_or_else(|| panic!("no {id} in {report}"))
}

pub fn gaps(document: &Value) -> &Vec<Value> {
    document["gaps"].as_array().expect("gaps")
}

/// The section and item of each client item that `document` reports as a gap.
pub fn client_gaps(document: &Value) -> Vec<(&str, &str)> {
    gaps(document)
        .iter()
        .filter(|gap| gap["gap_kind"] == "client_item_unconfirmed")
        .map(|gap| {
            let detail = gap["detail"].as_str().expect("gap detail");
            let item = detail.split_whitespace().next().expect("item id");
            (gap["subject"].as_str().expect("gap section"), item)
        })
        .collect()
}

/// The documents that `document` reports as incomplete for `section`.
pub fn incomplete<'a>(document: &'a Value, section: &str) -> Vec<&'a str> {
    gaps(document)
        .iter()
        .filter(|gap| gap["gap_kind"] == "section_document_incomplete" && gap["subject"] == section)
        .map(|gap| {
            let detail = gap["detail"].as_str().expect("gap detail");
            detail.split_whitespace().next().expect("document id")
        })
        .collect()
}

/// The outcome of each clause of one set in an evaluation.
pub fn outcomes<'a>(evaluation: &'a Value, key: [&str; 3]) -> Vec<(&'a str, &'a str)> {
    let [authority, id, version] = key;
    evaluation["sets"]
        .as_array()
        .and_then(|sets| {
            sets.iter().find(|set| {
                set["key"]["authority"] == authority
                    && set["key"]["id"] == id
                    && set["key"]["version"] == version
            })
        })
        .and_then(|set| set["report"]["clauses"].as_array())
        .unwrap_or_else(|| panic!("no {authority}/{id}@{version} in {evaluation}"))
        .iter()
        .map(|clause| {
            (
                clause["clauseId"].as_str().expect("clause id"),
                clause["outcome"].as_str().expect("clause outcome"),
            )
        })
        .collect()
}

/// The cells of the row of `section` in the Markdown package index.
pub fn index_row<'a>(index: &'a str, section: &str) -> Vec<&'a str> {
    let line = index
        .lines()
        .find(|line| line.starts_with(&format!("| {section} |")))
        .unwrap_or_else(|| panic!("no section {section} in {index}"));
    line.trim_matches('|').split('|').map(str::trim).collect()
}

/// The cells of the row of `section` in the exported package.
pub fn docx_row(document: &Value, section: &str) -> Vec<String> {
    super::docx::rows(document)
        .into_iter()
        .find(|row| row.first().is_some_and(|id| id == section))
        .unwrap_or_else(|| panic!("no section {section} in the DOCX"))
}
