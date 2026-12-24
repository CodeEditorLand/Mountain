//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingResolve: resolve the best keybinding rule
//!
//! ## Contract
//!
//! - `Fn::Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire
//!   method `keybinding:resolve`; fetches the provider's resolved rules, keeps
//!   rules whose normalised `key` equals argument 0 and whose `when` clause
//!   passes for argument 1 (context object, default `{}`), ranks them by source
//!   weight then when-clause specificity, and returns the winning rule or
//!   `null`.
//! - `MUST` rank sources user (3) > dynamic (2) > extension (1) > other (0)
//!   (mechanism: `SourceWeight::Fn` `match`).
//! - `MUST` drop a rule whose when clause fails to parse (mechanism:
//!   `deserialize::EvaluateClause` answers `false`).
//! - Refuses a missing or non-string key expression by returning
//!   `"keybinding:resolve requires a key expression"` (mechanism:
//!   `M!`/`Require`).
//! - Refuses a provider failure by returning the provider error string
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - A rule with no `when` clause passes with specificity 0.
//! - Rules tied on source weight and specificity resolve to the last one in the
//!   provider's order (mechanism: `Iterator::max_by_key`).
//! - Compares only `key` and `when`; `args` and other rule fields do not affect
//!   the match.
//! - Nothing bound yields `null`.
//!
//! Implementation detail: `SourceWeight::Fn` is read by `Fn::Fn` alone, so it
//! lives here rather than at its own address.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "KeybindingResolve/SourceWeight.rs"]
pub mod SourceWeight;

#[path = "KeybindingResolve/Fn.rs"]
pub mod Fn;
