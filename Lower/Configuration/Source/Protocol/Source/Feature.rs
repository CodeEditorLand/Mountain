//! # Protocol::Source::Feature: declared flags against the ones the source tests
//!
//! ## Contract
//!
//! - `Contract`: the manifest path, source root and the located-feature record.
//! - `Read`: `Declared::Fn`, `Referenced::Fn`, `Files::Fn` and their visitors.
//! - `Report`: `Undeclared::Fn` and `UndeclaredAt::Fn`.
//! - `MUST` read feature names from parsed `syn` attributes, so a comment
//!   mentioning `feature = "x"` contributes nothing.
//! - Refuses a manifest that declares no feature, or a source tree that tests
//!   none, by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reports the difference only; whether the flag should be declared or the
//!   gate removed is a product decision.
//! - `Declared` reads `[features]` line by line rather than as TOML: only `key
//!   = ...` lines before the next `[section]` are read.
//! - A file `Referenced` or `UndeclaredAt` cannot read or parse is skipped.
//!
//! Implementation detail: `Located` and `Collector` are private and used by
//! `Referenced` and `UndeclaredAt` alone.

pub mod Contract;

pub mod Read;

pub mod Report;
