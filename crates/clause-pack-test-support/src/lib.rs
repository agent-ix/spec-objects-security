//! Test support for a clause pack: a module whose manifest lists clause sets.
//!
//! - [`Pack`] and [`bind_pack!`]: the paths, CLI calls and clause sets of one
//!   pack repository.
//! - [`check_module`]: whether a manifest, its files and its output catalogs
//!   agree.
//! - [`ClauseIndex`]: whether installed modules hold a crosswalk target.
//! - [`files`], [`copy_tree`], [`scratch_dir`] and [`installed_module_args`]:
//!   helpers for a corpus that a test composes, bound to no pack.
//!
//! The crate is for tests. Its functions panic on a broken repository, and name
//! the path.

mod corpus;
mod crosswalk;
mod manifest;
mod pack;

pub use corpus::{copy_tree, files, installed_module_args, scratch_dir};
pub use crosswalk::{Absent, ClauseIndex, ClauseRef};
pub use manifest::{ClauseModule, ClauseSetFile, Problem, check_module};
pub use pack::{Outcome, Pack, Query, run};
