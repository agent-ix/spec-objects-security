//! Whether installed modules hold the clause that a crosswalk names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ix_trace_rs::implements;
use serde_json::Value;

use crate::manifest::{Problems, read_manifest, read_set};

/// One clause of one clause set: the `target` of a crosswalk.
///
/// It is flat and reads a JSON value. The crate does not take the types of
/// `quire-rs`, which would add the engine to the test build of every pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClauseRef {
    /// Authority of the set.
    pub authority: String,
    /// Set id.
    pub id: String,
    /// Set version.
    pub version: String,
    /// Clause id.
    pub clause: String,
}

impl ClauseRef {
    /// Read `{"set": {"authority", "id", "version"}, "clause"}`, the form of a
    /// crosswalk target.
    pub fn from_json(target: &Value) -> Option<ClauseRef> {
        let text = |value: &Value| value.as_str().map(str::to_string);
        Some(ClauseRef {
            authority: text(&target["set"]["authority"])?,
            id: text(&target["set"]["id"])?,
            version: text(&target["set"]["version"])?,
            clause: text(&target["clause"])?,
        })
    }

    /// `authority/id@version` of the set.
    pub fn set_key(&self) -> String {
        format!("{}/{}@{}", self.authority, self.id, self.version)
    }
}

/// Why a target does not resolve.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Absent {
    /// No module holds the clause set.
    #[error("no installed module holds {0}")]
    Set(String),
    /// The set is held and lacks the clause.
    #[error("{set} has no clause {clause}")]
    Clause {
        /// `authority/id@version` of the set.
        set: String,
        /// The clause id that it lacks.
        clause: String,
    },
}

/// The clause ids of each clause set that some modules hold.
#[derive(Debug, Clone, Default)]
pub struct ClauseIndex {
    sets: BTreeMap<(String, String, String), BTreeSet<String>>,
}

impl ClauseIndex {
    /// Index the clause sets of each module directory. A module without clause
    /// sets adds nothing. A module or a listed set that cannot be read is an
    /// error, so that it is never taken for an absent target.
    #[implements("FR-083-AC-4", "FR-083-AC-5")]
    pub fn load<P: AsRef<Path>>(modules: &[P]) -> Result<ClauseIndex, Problems> {
        let mut index = ClauseIndex::default();
        let mut problems = Vec::new();
        for module in modules {
            let module = module.as_ref();
            let listed = match read_manifest(module) {
                Ok((_, listed)) => listed.unwrap_or_default(),
                Err(problem) => {
                    problems.push(problem);
                    continue;
                }
            };
            for file in listed {
                match read_set(module, &file) {
                    Ok(set) => {
                        let clauses = set.clause_ids();
                        index
                            .sets
                            .entry((set.authority, set.id, set.version))
                            .or_default()
                            .extend(clauses);
                    }
                    Err(problem) => problems.push(problem),
                }
            }
        }
        if problems.is_empty() {
            Ok(index)
        } else {
            Err(Problems(problems))
        }
    }

    /// Whether `target` is held, and if not, what is absent.
    #[implements("FR-083-AC-4")]
    pub fn resolve(&self, target: &ClauseRef) -> Result<(), Absent> {
        let identity = (
            target.authority.clone(),
            target.id.clone(),
            target.version.clone(),
        );
        match self.sets.get(&identity) {
            None => Err(Absent::Set(target.set_key())),
            Some(clauses) if clauses.contains(&target.clause) => Ok(()),
            Some(_) => Err(Absent::Clause {
                set: target.set_key(),
                clause: target.clause.clone(),
            }),
        }
    }
}
