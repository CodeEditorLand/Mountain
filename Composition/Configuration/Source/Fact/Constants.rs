//! # MountainComposition::Fact::Constants: Mountain's upstream constants from Rest's facts
//!
//! ## Contract
//!
//! - `EmitConstants(&mut Build) -> Result<(), Box<dyn std::error::Error>>`:
//!   read the typed `Store::Upstream::Constant` rows from
//!   `Target/Knowledge.redb` (Rest's reflection of `Fact::Constants`' pointer
//!   list) into the shared `Store::Upstream::Constant::Type` and
//!   write `Configuration/Generated/Rest/Constants.rs` with the named consts
//!   Mountain reads.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module text from the
//!   typed store rows; every const carries its upstream `<file>:<line>` origin
//!   as its doc comment.
//! - `MUST` keep the upstream values out of this file: only the store path and
//!   the symbol-to-const selectors are literals (mechanism: the join over
//!   `Row`).
//! - `MUST` refuse a missing store or fact instead of reusing a stale generated
//!   file (mechanism: `Require_Fact` returns `Err` and `EmitConstants`
//!   propagates it).
//! - Refuses a store that cannot be read or a selected symbol that is absent
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer values itself; Rest owns the upstream scan.
//! - Does not create directories or read the generated file; Mountain's
//!   consumers compile it in.

pub mod Facts;

pub mod File;

pub mod Selected;

pub mod ManagedSettingsPathSymbol;

pub mod ManagedSettingsFileNameConst;

pub mod EmitConstants;

pub mod Fn;

pub mod Find;
