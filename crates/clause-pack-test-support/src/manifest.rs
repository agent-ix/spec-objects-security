//! Whether a module's manifest, its clause-set files and its output catalogs
//! agree.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use saphyr::{LoadableYamlNode, Yaml};
use serde_json::Value;

use crate::corpus::files;
use crate::crosswalk::ClauseRef;

/// One disagreement of a module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// `manifest.yaml` cannot be read, or lacks a name or its clause sets.
    Manifest(String),
    /// A listed file cannot be read as a clause set.
    Unreadable {
        /// The path as the manifest lists it.
        file: String,
        /// What is wrong with it.
        reason: String,
    },
    /// A JSON file under `clauses/` that the manifest does not list.
    Unlisted(String),
    /// A file that the manifest lists more than once.
    ListedTwice(String),
    /// Two files with the same authority, id and version.
    DuplicateSet {
        /// `authority/id@version`.
        key: String,
        /// The second file with that key.
        file: String,
    },
    /// A clause expects an output that its set's catalog lacks.
    UncataloguedOutput {
        /// The clause set file.
        file: String,
        /// The clause id.
        clause: String,
        /// The output name.
        output: String,
    },
    /// Two sets give one output name a different kind or description.
    CatalogConflict {
        /// The output name.
        output: String,
        /// The file that declared the name first.
        first: String,
        /// The file that declares it differently.
        second: String,
    },
}

impl fmt::Display for Problem {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Manifest(reason) => write!(out, "manifest.yaml: {reason}"),
            Problem::Unreadable { file, reason } => write!(out, "{file}: {reason}"),
            Problem::Unlisted(file) => write!(out, "{file}: not listed in manifest.yaml"),
            Problem::ListedTwice(file) => write!(out, "{file}: listed twice in manifest.yaml"),
            Problem::DuplicateSet { key, file } => write!(out, "{file}: a second set {key}"),
            Problem::UncataloguedOutput {
                file,
                clause,
                output,
            } => write!(
                out,
                "{file}: clause {clause} expects `{output}`, which the catalog lacks"
            ),
            Problem::CatalogConflict {
                output,
                first,
                second,
            } => write!(out, "`{output}` differs between {first} and {second}"),
        }
    }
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
    Ok(ClauseSetFile {
        file: file.to_string(),
        authority,
        id,
        version,
        document,
    })
}

/// The clause sets of the module at `dir`, or every disagreement between its
/// manifest, its files and its output catalogs.
pub fn check_module(dir: &Path) -> Result<ClauseModule, Vec<Problem>> {
    let (name, listed) = read_manifest(dir).map_err(|problem| vec![problem])?;
    let listed = match listed {
        Some(listed) if !listed.is_empty() => listed,
        _ => return Err(vec![Problem::Manifest("no `clause_sets`".to_string())]),
    };

    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    let mut sets: Vec<ClauseSetFile> = Vec::new();
    for file in &listed {
        if !seen.insert(file.as_str()) {
            problems.push(Problem::ListedTwice(file.clone()));
            continue;
        }
        match read_set(dir, file) {
            Ok(set) => {
                if sets.iter().any(|other| other.key() == set.key()) {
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
            if path.extension().is_some_and(|ext| ext == "json") && !seen.contains(file.as_str()) {
                problems.push(Problem::Unlisted(file));
            }
        }
    }

    check_catalogs(&sets, &mut problems);

    if problems.is_empty() {
        Ok(ClauseModule { name, sets })
    } else {
        Err(problems)
    }
}

fn check_catalogs(sets: &[ClauseSetFile], problems: &mut Vec<Problem>) {
    let mut declared: BTreeMap<&str, (&str, &Value, &Value)> = BTreeMap::new();
    for set in sets {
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
