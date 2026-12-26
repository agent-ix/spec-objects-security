//! Test support for a clause pack: a module whose manifest lists clause sets.
//!
//! - [`Pack`] and [`bind_pack!`]: the paths, CLI calls and clause sets of one
//!   pack repository.
//! - [`check_module`]: whether a manifest, its files and its output catalogs
//!   agree; [`check_output_names`]: whether its sets agree on each output name.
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
pub use manifest::{
    ClauseModule, ClauseSetFile, Problem, Problems, check_module, check_output_names,
};
pub use pack::{Outcome, Pack, Query, run};

/// The examples of the README, compiled by `cargo test --doc`.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
