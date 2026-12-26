//! Files and module arguments for a corpus that a test composes.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use ix_trace_rs::implements;

/// Every file under `dir`, relative to it, in path order.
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

/// Copy every file under `from` to the same relative path under `to`.
#[implements("FR-083-AC-6")]
pub fn copy_tree(from: &Path, to: &Path) {
    for path in files(from) {
        let target = to.join(&path);
        fs::create_dir_all(target.parent().expect("parent")).expect("create dir");
        fs::copy(from.join(&path), target).expect("copy");
    }
}

/// An empty directory `<name>-<process id>-<sequence>` under the temporary directory. A
/// directory of that name from an earlier run is removed first.
pub fn scratch_dir(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("{name}-{}-{sequence}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

/// `--module <dir>` for each `spec-*` module installed in `dir`, in name order.
#[implements("FR-083-AC-1")]
pub fn installed_module_args(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", dir.display()))
        .map(|entry| {
            entry
                .expect("module entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.starts_with("spec-"))
        .collect();
    names.sort();
    let mut args = Vec::new();
    for name in names {
        args.push("--module".to_string());
        args.push(dir.join(name).display().to_string());
    }
    args
}
