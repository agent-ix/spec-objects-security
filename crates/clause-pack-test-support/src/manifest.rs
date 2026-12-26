//! Whether a module's manifest, its clause-set files and its output catalogs
//! agree.
//!
//! Only JSON clause sets are read. Quire also reads YAML ones; a pack lists none,
//! and a listed one is reported.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ix_trace_rs::implements;
use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;

use crate::corpus::files;
use crate::crosswalk::ClauseRef;

/// One disagreement of a module.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Problem {
    /// `manifest.yaml` cannot be read, or lacks a name or its clause sets.
    #[error("manifest.yaml: {0}")]
    Manifest(String),
    /// A listed file cannot be read as a clause set.
    #[error("{file}: {reason}")]
    Unreadable {
        /// The path as the manifest lists it.
        file: String,
        /// What is wrong with it.
        reason: String,
    },
    /// A JSON or YAML file under `clauses/` that the manifest does not list.
    #[error("{0}: not listed in manifest.yaml")]
    Unlisted(String),
    /// A file that the manifest lists more than once.
    #[error("{0}: listed twice in manifest.yaml")]
    ListedTwice(String),
    /// Two files with the same authority, id and version.
    #[error("{file}: a second set {key}")]
    DuplicateSet {
        /// `authority/id@version`.
        key: String,
        /// The second file with that key.
        file: String,
    },
    /// A clause expects an output that its set's catalog lacks.
    #[error("{file}: clause {clause} expects `{output}`, which the catalog lacks")]
    UncataloguedOutput {
        /// The clause set file.
        file: String,
        /// The clause id.
        clause: String,
        /// The output name.
        output: String,
    },
    /// Two sets give one output name a different kind or description. Only
    /// [`check_output_names`] reports it.
    #[error("`{output}` differs between {first} and {second}")]
    CatalogConflict {
        /// The output name.
        output: String,
        /// The file that declared the name first.
        first: String,
        /// The file that declares it differently.
        second: String,
    },
}

/// Every disagreement that a check found. It displays one per line.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", lines(.0))]
pub struct Problems(pub Vec<Problem>);

fn lines(problems: &[Problem]) -> String {
    let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
    lines.join("\n")
}

/// One clause set that a manifest lists.
#[derive(Debug, Clone)]
pub struct ClauseSetFile {
    /// The path as the manifest lists it.
    pub file: String,
    /// Authority.
    pub authority: String,
    /// Set id.
    pub id: String,
    /// Set version.
    pub version: String,
    /// The whole document.
    pub document: Value,
}

impl ClauseSetFile {
    /// `authority/id@version`.
    pub fn key(&self) -> String {
        format!("{}/{}@{}", self.authority, self.id, self.version)
    }

    /// The ids of the set's clauses.
    pub fn clause_ids(&self) -> BTreeSet<String> {
        self.document["clauses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|clause| clause["id"].as_str().map(str::to_string))
            .collect()
    }

    /// The source clause and target of each entry of `crosswalks`. It panics on
    /// an entry without them.
    pub fn crosswalks(&self) -> Vec<(String, ClauseRef)> {
        self.document["crosswalks"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| {
                let source = row["sourceClause"].as_str();
                let target = ClauseRef::from_json(&row["target"]);
                match (source, target) {
                    (Some(source), Some(target)) => (source.to_string(), target),
                    _ => panic!("{}: a crosswalk without source or target: {row}", self.file),
                }
            })
            .collect()
    }
}

/// A module whose manifest, files and catalogs agree.
#[derive(Debug, Clone)]
pub struct ClauseModule {
    /// The `name` of the manifest.
    pub name: String,
    /// The clause sets in the order of the manifest.
    pub sets: Vec<ClauseSetFile>,
}

/// The `name` and `clause_sets` of a manifest. A manifest without
/// `clause_sets` gives `None` for them.
pub(crate) fn read_manifest(module: &Path) -> Result<(String, Option<Vec<String>>), Problem> {
    let text = fs::read_to_string(module.join("manifest.yaml"))
        .map_err(|e| Problem::Manifest(format!("{}: {e}", module.display())))?;
    let documents = Yaml::load_from_str(&text).map_err(|e| Problem::Manifest(e.to_string()))?;
    let manifest = documents
        .first()
        .ok_or_else(|| Problem::Manifest("empty".to_string()))?;
    let name = manifest
        .as_mapping_get("name")
        .and_then(|name| name.as_str())
        .ok_or_else(|| Problem::Manifest("no `name`".to_string()))?
        .to_string();
    let Some(listed) = manifest.as_mapping_get("clause_sets") else {
        return Ok((name, None));
    };
    let listed = listed
        .as_sequence()
        .ok_or_else(|| Problem::Manifest("`clause_sets` is not a list".to_string()))?
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| Problem::Manifest("a `clause_sets` entry is not a path".to_string()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((name, Some(listed)))
}

/// Read one listed clause set of `module`.
pub(crate) fn read_set(module: &Path, file: &str) -> Result<ClauseSetFile, Problem> {
    let unreadable = |reason: String| Problem::Unreadable {
        file: file.to_string(),
        reason,
    };
    if Path::new(file).extension().is_none_or(|ext| ext != "json") {
        return Err(unreadable("only JSON clause sets are read".to_string()));
    }
    let text = fs::read_to_string(module.join(file)).map_err(|e| unreadable(e.to_string()))?;
    let document: Value = serde_json::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
    let field = |name: &str| {
        document[name]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| unreadable(format!("no `{name}`")))
    };
    let (authority, id, version) = (field("authority")?, field("id")?, field("version")?);
    let clauses = document["clauses"]
        .as_array()
        .ok_or_else(|| unreadable("no `clauses` list".to_string()))?;
    if clauses.iter().any(|clause| clause["id"].as_str().is_none()) {
        return Err(unreadable("a clause without an `id`".to_string()));
    }
    for clause in clauses {
        if clause.get("expectedOutputs").is_some_and(|outputs| {
            !outputs
                .as_array()
                .is_some_and(|items| items.iter().all(Value::is_string))
        }) {
            return Err(unreadable(
                "expectedOutputs must be a list of strings".to_string(),
            ));
        }
    }
    if document.get("outputCatalog").is_some_and(|catalog| {
        !catalog.as_object().is_some_and(|entries| {
            entries
                .values()
                .all(|entry| entry["kind"].is_string() && entry["description"].is_string())
        })
    }) {
        return Err(unreadable(
            "outputCatalog must map names to entries with a kind and description".to_string(),
        ));
    }
    if document.get("crosswalks").is_some_and(|crosswalks| {
        !crosswalks.as_array().is_some_and(|rows| {
            rows.iter().all(|row| {
                row["sourceClause"].is_string() && ClauseRef::from_json(&row["target"]).is_some()
            })
        })
    }) {
        return Err(unreadable(
            "crosswalks must list entries with a sourceClause and target".to_string(),
        ));
    }
    Ok(ClauseSetFile {
        file: file.to_string(),
        authority,
        id,
        version,
        document,
    })
}

/// The clause sets of the module at `dir`, or every disagreement between its
/// manifest, its files and each set's output catalog.
#[implements("FR-083-AC-2", "FR-083-AC-3", "FR-083-AC-9")]
pub fn check_module(dir: &Path) -> Result<ClauseModule, Problems> {
    let (name, listed) = read_manifest(dir).map_err(|problem| Problems(vec![problem]))?;
    let listed = match listed {
        Some(listed) if !listed.is_empty() => listed,
        _ => {
            let problem = Problem::Manifest("no `clause_sets`".to_string());
            return Err(Problems(vec![problem]));
        }
    };

    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    let mut identities = BTreeSet::new();
    let mut sets: Vec<ClauseSetFile> = Vec::new();
    for file in &listed {
        if !seen.insert(file.as_str()) {
            problems.push(Problem::ListedTwice(file.clone()));
            continue;
        }
        match read_set(dir, file) {
            Ok(set) => {
                if !identities.insert((set.authority.clone(), set.id.clone(), set.version.clone()))
                {
                    problems.push(Problem::DuplicateSet {
                        key: set.key(),
                        file: file.clone(),
                    });
                }
                sets.push(set);
            }
            Err(problem) => problems.push(problem),
        }
    }

    let clauses = dir.join("clauses");
    if clauses.is_dir() {
        for path in files(&clauses) {
            let file = format!("clauses/{}", path.display());
            let is_set = path
                .extension()
                .is_some_and(|ext| ext == "json" || ext == "yaml" || ext == "yml");
            if is_set && !seen.contains(file.as_str()) {
                problems.push(Problem::Unlisted(file));
            }
        }
    }

    check_expected_outputs(&sets, &mut problems);

    if problems.is_empty() {
        Ok(ClauseModule { name, sets })
    } else {
        Err(Problems(problems))
    }
}

fn check_expected_outputs(sets: &[ClauseSetFile], problems: &mut Vec<Problem>) {
    for set in sets {
        let catalog = set.document["outputCatalog"].as_object();
        for clause in set.document["clauses"].as_array().into_iter().flatten() {
            for output in clause["expectedOutputs"].as_array().into_iter().flatten() {
                let output = output.as_str().unwrap_or_default();
                if !catalog.is_some_and(|catalog| catalog.contains_key(output)) {
                    problems.push(Problem::UncataloguedOutput {
                        file: set.file.clone(),
                        clause: clause["id"].as_str().unwrap_or_default().to_string(),
                        output: output.to_string(),
                    });
                }
            }
        }
    }
}

/// Whether every set of `module` that declares an output name gives it the same
/// kind and description. `clause-set-v1` does not ask for this: a catalog
/// belongs to one set. A pack with one catalog for all its sets calls it.
#[implements("FR-083-AC-8")]
pub fn check_output_names(module: &ClauseModule) -> Result<(), Problems> {
    let mut declared: BTreeMap<&str, (&str, &Value, &Value)> = BTreeMap::new();
    let mut problems = Vec::new();
    for set in &module.sets {
        let catalog = set.document["outputCatalog"].as_object();
        for (output, entry) in catalog.into_iter().flatten() {
            let (kind, description) = (&entry["kind"], &entry["description"]);
            let (first, first_kind, first_description) =
                *declared
                    .entry(output)
                    .or_insert((&set.file, kind, description));
            if kind != first_kind || description != first_description {
                problems.push(Problem::CatalogConflict {
                    output: output.clone(),
                    first: first.to_string(),
                    second: set.file.clone(),
                });
            }
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(Problems(problems))
    }
}
