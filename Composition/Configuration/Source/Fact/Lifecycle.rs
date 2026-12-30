//! # MountainComposition::Fact::Lifecycle: Mountain's lifecycle phases from Rest's facts
//!
//! ## Contract
//!
//! - `EmitLifecycle(&mut Build) -> Result<(), Box<dyn std::error::Error>>`:
//!   read the typed `Store::Upstream::LifecyclePhase` rows from
//!   `Target/Knowledge.redb` (Rest's reflection of VS Code's `LifecyclePhase`
//!   enum) into the shared `Common::LifecyclePhase::Row::Row` and write
//!   `Configuration/Generated/Rest/Lifecycle.rs` with the named `u8` consts
//!   Mountain reads.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module text from the
//!   typed store rows; every const carries its upstream `<file>:<line>` origin
//!   as its doc comment.
//! - `MUST` keep the upstream values out of this file: only the store path and
//!   the symbol selectors are literals (mechanism: the join over `Row`).
//! - `MUST` refuse a missing store or fact instead of reusing a stale generated
//!   file (mechanism: `Require_Fact` returns `Err` and `EmitLifecycle`
//!   propagates it).
//! - Refuses a store that cannot be read, a selected symbol that is absent or a
//!   value outside `u8` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer values itself; Rest owns the upstream scan.
//! - Does not create directories or read the generated file; Mountain's
//!   consumers compile it in.

pub mod Facts;

pub mod File;

pub mod Selected;

pub mod EmitLifecycle;

pub mod Fn;

pub mod Find;
