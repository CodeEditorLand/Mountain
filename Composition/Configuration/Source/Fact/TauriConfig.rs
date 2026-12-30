//! # MountainComposition::Fact::TauriConfig: Mountain's Tauri values from Rest's facts
//!
//! ## Contract
//!
//! - `EmitTauriConfig(&mut Build) -> Result<(), Box<dyn std::error::Error>>`:
//!   read the typed `Store::Upstream::TauriConfig` rows from
//!   `Target/Knowledge.redb` (Rest's reflection of
//!   `Element/Mountain/tauri.conf.json`) and write
//!   `Configuration/Generated/Rest/TauriConfig.rs` with the named consts
//!   Mountain reads.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module text from the
//!   typed store rows; every const carries its upstream `<file>:<line>` origin
//!   as its doc comment.
//! - `MUST` keep the upstream values out of this file: only the store path and
//!   the key-to-const selectors are literals (mechanism: the join over the
//!   shared `Common::TauriConfig::Row::Row`).
//! - `MUST` refuse a missing store or fact instead of reusing a stale generated
//!   file (mechanism: `Require_Fact` returns `Err` and `EmitTauriConfig`
//!   propagates it).
//! - Refuses a store that cannot be read or a selected key that is absent or
//!   not a string (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer values itself; Rest owns the config scan.
//! - Does not create directories or read the generated file; Mountain's
//!   consumers compile it in.

pub mod Facts;

pub mod File;

pub mod Selected;

pub mod EmitTauriConfig;

pub mod Fn;

pub mod Find;
