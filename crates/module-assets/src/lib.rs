//! Compile-time embedded files shipped by the security module.

#![forbid(unsafe_code)]

/// One file in the module, named relative to its module root.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Asset {
    /// Stable module-relative path, using `/` separators.
    pub path: &'static str,
    /// Exact file contents embedded in the compiled binary.
    pub bytes: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

/// Returns the complete, lexically sorted set of module files embedded at compile time.
#[must_use]
pub fn assets() -> &'static [Asset] {
    ASSETS
}

#[cfg(test)]
mod tests {
    use super::assets;

    #[test]
    fn embeds_module_files_at_stable_relative_paths_with_exact_bytes() {
        let assets = assets();

        assert_eq!(assets.len(), 288);
        assert!(assets.windows(2).all(|pair| pair[0].path < pair[1].path));

        let manifest = assets
            .iter()
            .find(|asset| asset.path == "manifest.yaml")
            .expect("module manifest is embedded");
        assert_eq!(
            manifest.bytes,
            include_bytes!("../../../spec_objects_security/manifest.yaml")
        );

        let clause = assets
            .iter()
            .find(|asset| asset.path == "clauses/nis2-2024-2690.json")
            .expect("module clause is embedded");
        assert_eq!(
            clause.bytes,
            include_bytes!("../../../spec_objects_security/clauses/nis2-2024-2690.json")
        );
    }
}
