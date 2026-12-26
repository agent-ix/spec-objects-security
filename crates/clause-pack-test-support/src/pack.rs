//! One pack repository: its paths, its clause sets and the CLI calls on them.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::implements;

use crate::corpus::{installed_module_args, scratch_dir};

/// What a command printed and whether it succeeded.
pub struct Outcome {
    /// Whether the exit status was zero.
    pub success: bool,
    /// Standard output.
    pub stdout: String,
    /// Standard output followed by standard error.
    pub text: String,
}

/// Run `command` to its end. It panics when the program cannot be started.
pub fn run(command: &mut Command) -> Outcome {
    let output = command.output().unwrap_or_else(|e| {
        panic!(
            "{}: {e}; run `make modules`",
            Path::new(command.get_program()).display()
        )
    });
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let text = format!("{stdout}\n{}", String::from_utf8_lossy(&output.stderr));
    Outcome {
        success: output.status.success(),
        stdout,
        text,
    }
}

/// One `quire clauses evaluate` call: `authority/set@version` and the
/// `key=value` context dimensions.
pub struct Query {
    /// The clause set, as `authority/set@version`.
    pub key: String,
    /// The `key=value` context dimensions.
    pub context: Vec<String>,
}

impl Query {
    /// A query for `key`, without its surrounding white space.
    pub fn parse(key: &str, context: Vec<String>) -> Query {
        Query {
            key: key.trim().to_string(),
            context,
        }
    }

    fn parts(&self) -> (&str, &str, &str) {
        let (authority, rest) = self
            .key
            .split_once('/')
            .expect("<authority>/<set>@<version>");
        let (set, version) = rest.split_once('@').expect("<authority>/<set>@<version>");
        (authority, set, version)
    }
}

/// A clause pack repository at a root that the caller gives.
pub struct Pack {
    root: PathBuf,
    quire_path: PathBuf,
    quoin_path: PathBuf,
}

impl Pack {
    /// The pack whose repository is at `root`, which is
    /// `env!("CARGO_MANIFEST_DIR")` for a pack's own tests.
    #[implements("FR-083-AC-1")]
    pub fn new(root: impl Into<PathBuf>) -> Pack {
        Pack {
            root: root.into(),
            quire_path: "tools/node_modules/.bin/quire".into(),
            quoin_path: "tools/node_modules/.bin/quoin".into(),
        }
    }

    /// Use these repository-relative CLI locations when the environment does
    /// not set `QUIRE` or `QUOIN`.
    pub fn with_tool_paths(mut self, quire: impl Into<PathBuf>, quoin: impl Into<PathBuf>) -> Self {
        self.quire_path = quire.into();
        self.quoin_path = quoin.into();
        self
    }

    /// The repository root.
    pub fn root(&self) -> PathBuf {
        self.root.clone()
    }

    /// `tests/fixtures` of the repository.
    #[implements("FR-083-AC-1")]
    pub fn fixtures(&self) -> PathBuf {
        self.root.join("tests").join("fixtures")
    }

    /// The npm package name without its scope.
    #[implements("FR-083-AC-1")]
    pub fn own_name(&self) -> String {
        let path = self.root.join("package.json");
        let package =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let package: serde_json::Value =
            serde_json::from_str(&package).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        package["name"]
            .as_str()
            .and_then(|name| name.strip_prefix("@agent-ix/"))
            .unwrap_or_else(|| panic!("{}: expected an @agent-ix package name", path.display()))
            .to_string()
    }

    /// The module directory: the npm package name with `_` for `-`.
    #[implements("FR-083-AC-1")]
    pub fn package(&self) -> PathBuf {
        self.root.join(self.own_name().replace('-', "_"))
    }

    /// The Quire CLI: `QUIRE`, or the one that `make modules` installs.
    pub fn quire(&self) -> PathBuf {
        self.tool("QUIRE", &self.quire_path)
    }

    /// The Quoin CLI: `QUOIN`, or the one that `make modules` installs.
    pub fn quoin(&self) -> PathBuf {
        self.tool("QUOIN", &self.quoin_path)
    }

    /// The installed modules: `MODULES_DIR`, or those that `make modules`
    /// installs.
    pub fn modules_dir(&self) -> PathBuf {
        self.tool("MODULES_DIR", Path::new("tools/node_modules/@agent-ix"))
    }

    fn tool(&self, variable: &str, installed: &Path) -> PathBuf {
        env::var_os(variable).map_or_else(|| self.root.join(installed), PathBuf::from)
    }

    /// The installed module `name`. It panics when the module is not installed.
    pub fn module_named(&self, name: &str) -> PathBuf {
        let module = self.modules_dir().join(name);
        assert!(
            module.join("manifest.yaml").is_file(),
            "{}: missing module; run `make modules`",
            module.display()
        );
        module
    }

    /// `--module <dir>` for each installed `spec-*` module, then this one.
    #[implements("FR-083-AC-1")]
    pub fn module_args(&self) -> Vec<String> {
        let mut args = installed_module_args(&self.modules_dir());
        args.push("--module".to_string());
        args.push(self.package().display().to_string());
        args
    }

    /// Evaluate one clause set of `module` as TSV.
    pub fn evaluate(&self, module: &Path, query: &Query) -> Outcome {
        let (authority, set, version) = query.parts();
        let mut command = Command::new(self.quire());
        command
            .args(["clauses", "evaluate", "--format", "tsv", "--module"])
            .arg(module)
            .args(["--authority", authority, "--set", set, "--version", version]);
        for entry in &query.context {
            command.args(["--context", entry]);
        }
        run(&mut command)
    }

    /// `quire publish-check` of `module`.
    pub fn publish_check(&self, module: &Path) -> Outcome {
        run(Command::new(self.quire())
            .args(["publish-check", "--module"])
            .arg(module))
    }

    /// The file name and `authority/id@version` of every clause-set file under
    /// `clauses/`, in name order.
    #[implements("FR-083-AC-1")]
    pub fn clause_set_files(&self) -> Vec<(String, String)> {
        let dir = self.package().join("clauses");
        let mut out: Vec<(String, String)> = fs::read_dir(&dir)
            .expect("clauses/")
            .map(|entry| entry.expect("entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .map(|path| {
                let set: serde_json::Value =
                    serde_json::from_str(&fs::read_to_string(&path).expect("clause set"))
                        .expect("clause set JSON");
                let key = format!(
                    "{}/{}@{}",
                    set["authority"].as_str().expect("authority"),
                    set["id"].as_str().expect("id"),
                    set["version"].as_str().expect("version")
                );
                let name = path
                    .file_name()
                    .expect("name")
                    .to_string_lossy()
                    .into_owned();
                (name, key)
            })
            .collect();
        out.sort();
        out
    }

    /// An empty directory for one test, named after this pack and `name`.
    pub fn scratch(&self, name: &str) -> PathBuf {
        scratch_dir(&format!("{}-{name}", self.own_name()))
    }
}

/// Define the helpers of [`Pack`] as free functions for the repository of the
/// calling package, and re-export the helpers that need no pack.
#[macro_export]
macro_rules! bind_pack {
    () => {
        $crate::bind_pack!($crate::Pack::new(env!("CARGO_MANIFEST_DIR")));
    };
    ($pack:expr) => {
        #[allow(unused_imports)]
        pub use $crate::{Outcome, Query, copy_tree, files, run};

        fn pack() -> $crate::Pack {
            $pack
        }

        pub fn root() -> ::std::path::PathBuf {
            pack().root()
        }

        pub fn fixtures() -> ::std::path::PathBuf {
            pack().fixtures()
        }

        pub fn own_name() -> ::std::string::String {
            pack().own_name()
        }

        pub fn package() -> ::std::path::PathBuf {
            pack().package()
        }

        pub fn quire() -> ::std::path::PathBuf {
            pack().quire()
        }

        pub fn quoin() -> ::std::path::PathBuf {
            pack().quoin()
        }

        pub fn modules_dir() -> ::std::path::PathBuf {
            pack().modules_dir()
        }

        pub fn module_named(name: &str) -> ::std::path::PathBuf {
            pack().module_named(name)
        }

        pub fn module_args() -> ::std::vec::Vec<::std::string::String> {
            pack().module_args()
        }

        pub fn evaluate(module: &::std::path::Path, query: &$crate::Query) -> $crate::Outcome {
            pack().evaluate(module, query)
        }

        pub fn publish_check(module: &::std::path::Path) -> $crate::Outcome {
            pack().publish_check(module)
        }

        pub fn clause_set_files() -> ::std::vec::Vec<(::std::string::String, ::std::string::String)>
        {
            pack().clause_set_files()
        }

        pub fn scratch(name: &str) -> ::std::path::PathBuf {
            pack().scratch(name)
        }
    };
}
