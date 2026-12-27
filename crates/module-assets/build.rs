//! Generates the compile-time table of files in the module asset directory.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let module_root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"))
        .join("../../spec_objects_security");
    let module_root = module_root
        .canonicalize()
        .expect("security module assets directory");
    let mut files = Vec::new();
    collect_files(&module_root, &mut files);
    files.sort_by_key(|file| {
        file.strip_prefix(&module_root)
            .expect("asset is under module root")
            .to_string_lossy()
            .replace('\\', "/")
    });

    let mut generated = String::from("static ASSETS: &[Asset] = &[\n");
    for file in files {
        let relative = file
            .strip_prefix(&module_root)
            .expect("asset is under module root")
            .to_str()
            .expect("module asset paths are UTF-8")
            .replace('\\', "/");
        println!("cargo:rerun-if-changed={}", file.display());
        generated.push_str(&format!(
            "    Asset {{ path: {:?}, bytes: include_bytes!({:?}) }},\n",
            relative, file
        ));
    }
    generated.push_str("];\n");

    let output = PathBuf::from(env::var_os("OUT_DIR").expect("output dir"));
    fs::write(output.join("assets.rs"), generated).expect("write embedded asset table");
}

fn collect_files(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("read module assets directory") {
        let path = entry.expect("read module asset entry").path();
        if path.is_dir() {
            collect_files(&path, files);
        } else if path.is_file() {
            files.push(path);
        }
    }
}
