//! Runs the README's commands for a new user, in an empty home, over the
//! package that `npm pack` makes from this checkout.

mod support;

use std::env;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::trace;
use support::{copy_tree, quire, quoin, root, scratch};

const PACKAGE: &str = "@agent-ix/spec-objects-security";

/// The two README sections with commands for a new user.
const SECTIONS: [&str; 2] = [
    "## Install this module via npm\n",
    "## How this module is used\n",
];

fn readme() -> String {
    fs::read_to_string(root().join("README.md")).expect("read the README")
}

/// The lines of the `bash` blocks of [`SECTIONS`], without blank lines and
/// comment lines.
fn commands(readme: &str) -> Vec<&str> {
    SECTIONS
        .iter()
        .flat_map(|heading| {
            let (_, after) = readme
                .split_once(heading)
                .unwrap_or_else(|| panic!("the README has no section {heading:?}"));
            let section = after.split("\n## ").next().unwrap_or_default();
            section.split("```bash\n").skip(1).flat_map(|block| {
                let (block, _) = block.split_once("\n```").expect("closed bash block");
                block.lines()
            })
        })
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .collect()
}

/// An empty home and an empty project, beside a copy of the checkout.
struct User {
    work: PathBuf,
    archive: PathBuf,
}

impl User {
    /// `change` edits the copy of the checkout before it is packed.
    fn new(name: &str, change: impl FnOnce(&Path)) -> Self {
        let work = scratch(name);
        let checkout = work.join("spec-objects-security");
        for directory in ["spec_objects_security", "scripts"] {
            copy_tree(&root().join(directory), &checkout.join(directory));
        }
        for file in ["package.json", "README.md", "LICENSE"] {
            fs::copy(root().join(file), checkout.join(file)).expect("copy the package file");
        }
        change(&checkout);
        for directory in ["home", "project", "bin"] {
            fs::create_dir(work.join(directory)).expect("create the directory");
        }
        for (name, program) in [("quoin", quoin()), ("quire", quire())] {
            let program = fs::canonicalize(&program)
                .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", program.display()));
            symlink(program, work.join("bin").join(name)).expect("put the program on the PATH");
        }
        let mut user = Self {
            work,
            archive: PathBuf::new(),
        };
        let packed = user
            .run(&checkout, "npm pack --silent")
            .expect("pack the package");
        user.archive = checkout.join(packed.lines().last().expect("archive name"));
        user
    }

    /// Runs one command line and returns its stdout. Fails with the command
    /// when it exits nonzero or is reported as deprecated.
    fn run(&self, directory: &Path, line: &str) -> Result<String, String> {
        let mut path = vec![self.work.join("bin")];
        path.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
        let output = Command::new("bash")
            .args(["-c", line])
            .current_dir(directory)
            .env("HOME", self.work.join("home"))
            .env("PATH", env::join_paths(path).expect("search path"))
            .env_remove("IX_HOME")
            .env_remove("IX_CONFIG_ROOT")
            .env_remove("GITHUB_REF_NAME")
            .output()
            .expect("run bash");
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !output.status.success() || stderr.contains("deprecated") {
            return Err(format!("`{line}` ({}): {stdout}{stderr}", output.status));
        }
        Ok(stdout)
    }

    /// Runs the README's commands in order in one project. The published
    /// package is replaced by the packed one.
    fn follow(&self, readme: &str) -> Result<(), String> {
        let project = self.work.join("project");
        let archive = self.archive.display().to_string();
        let mut variables = String::new();
        for line in commands(readme) {
            if line.starts_with("MODULE=") {
                variables = format!("{line}\n");
                continue;
            }
            let packed = line
                .replace(
                    &format!("npm install {PACKAGE}"),
                    &format!("npm install {archive}"),
                )
                .replace(
                    &format!("package:{PACKAGE}"),
                    &format!("path:node_modules/{PACKAGE}"),
                );
            self.run(&project, &format!("{variables}{packed}"))?;
        }
        Ok(())
    }

    fn remove(self) {
        fs::remove_dir_all(self.work).expect("remove the scratch directory");
    }
}

#[trace("FR-070-AC-4")]
#[test]
fn a_new_user_can_follow_the_readme() {
    let readme = readme();
    let lines = commands(&readme);
    for start in [
        "npm install ",
        "quoin module install package:",
        "quoin module install path:",
    ] {
        assert!(
            lines.iter().any(|line| line.starts_with(start)),
            "{lines:?}"
        );
    }

    let user = User::new("readme", |_| {});
    user.follow(&readme)
        .unwrap_or_else(|error| panic!("{error}"));

    let project = user.work.join("project");
    let listing = user
        .run(&project, "quoin module")
        .expect("list the modules");
    assert!(listing.contains("\"spec-objects-security\""), "{listing}");

    let record = project.join("spec/THREAT-001.md");
    let text = fs::read_to_string(&record).expect("the first record");
    let without: String = text
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("stride_category:"))
        .collect();
    assert_ne!(without, text);
    fs::write(&record, without).expect("write the record");
    let validations: Vec<_> = lines
        .iter()
        .filter(|line| line.starts_with("quire validate ") && !line.contains("$MODULE"))
        .collect();
    assert_eq!(validations.len(), 2, "{lines:?}");
    for line in validations {
        let error = user.run(&project, line).expect_err("an incomplete record");
        assert!(error.contains("stride_category"), "{error}");
    }
    user.remove();
}

/// The error of a user who follows `readme` over a changed checkout.
fn failure(name: &str, readme: &str, change: impl FnOnce(&Path)) -> String {
    let user = User::new(name, change);
    let error = user.follow(readme).expect_err("a broken README or package");
    user.remove();
    error
}

#[trace("FR-070-AC-5")]
#[test]
fn a_wrong_command_in_the_readme_is_found() {
    let readme = readme();
    for (from, to, reported) in [
        (
            "quoin catalog list",
            "quoin catalogue list",
            "`quoin catalogue list",
        ),
        (
            "path:../spec-objects-security/spec_objects_security",
            "path:../spec-objects-security",
            "`quoin module install path:../spec-objects-security`",
        ),
        (
            "quoin module install package:",
            "quoin plugin install package:",
            "`quoin plugin install ",
        ),
    ] {
        let changed = readme.replacen(from, to, 1);
        assert_ne!(changed, readme, "{from}");
        let error = failure("readme-command", &changed, |_| {});
        assert!(error.starts_with(reported), "{error}");
    }
}

#[trace("FR-070-AC-5")]
#[test]
fn a_package_that_a_new_user_cannot_use_is_found() {
    let edit = |checkout: &Path, file: &str, from: &str, to: &str| {
        let path = checkout.join(file);
        let text = fs::read_to_string(&path).expect("read the package file");
        let changed = text.replacen(from, to, 1);
        assert_ne!(changed, text, "{from}");
        fs::write(path, changed).expect("write the package file");
    };
    let error = failure("readme-files", &readme(), |checkout| {
        edit(checkout, "package.json", "    \"skeletons/\",\n", "");
    });
    assert!(error.starts_with("`cp "), "{error}");

    let error = failure("readme-version", &readme(), |checkout| {
        edit(
            checkout,
            "spec_objects_security/manifest.yaml",
            "\nversion: ",
            "\nversion: v",
        );
    });
    assert!(
        error.starts_with("`quoin module install ") && error.contains("version"),
        "{error}"
    );
}
