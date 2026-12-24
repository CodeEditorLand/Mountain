//! # Lower: one projection into Rust tokens
//!
//! ## Contract
//!
//! - `Lowering::Entry::Plan::Fn(<Text>) -> Result<String, String>`: parses
//!   `<Text>` as JSON, requires `Schema == Contract::Schema::Const`, and
//!   expands it through `Lowering::Entry::Expand::Fn`.
//! - `Lowering::Entry::Expand::Fn(<JSON>) -> Result<String, String>`: lowers
//!   the projection to tokens, parses them with `syn` and returns formatted
//!   Rust source.
//! - `MUST` reject a schema other than `Land.BehaviouralIR/0` before lowering
//!   anything.
//! - `MUST` record a member with no body in the generated `UNSUPPORTED` list
//!   instead of emitting it.
//! - Refuses invalid JSON, a foreign or missing schema, an unsupported type,
//!   partial parameter defaults, an unknown delegate base, a record literal
//!   missing a field, a constructor arity mismatch and malformed closure
//!   spellings (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - Does not read files, parse TypeScript or name OXC: it takes a string
//!   literal holding a projection and returns tokens.
//! - Lowers only `U32`, `I32`, `Boolean`, `String`, `Unit`, `Option:`,
//!   `Vec<...>` and `Fn~...~...`; any other type is a build error.
//! - Does not express partial default sets: all parameters must have a default
//!   or none may.
//! - Reads only the projection fields it declares; unknown JSON fields are
//!   ignored by serde.
//!
//! Because: the consumer build closure stays free of `Maintain` and OXC, and
//! the schema is declared on both sides because `Common` depends on Tauri,
//! Tokio and Prometheus.
//!
//! Crate root: declares `Template`, `CLI`, `Protocol`, `Track`, `Lowering`,
//! `Model` and the test module `TrackTest`; the lowering lives under
//! `Lowering` and the projection records under `Model`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Template;

/// The parser tree and the dispatch.
pub mod CLI;

pub mod Protocol;

pub mod Track;

pub mod Lowering;

pub mod Model;

#[cfg(test)]
mod TrackTest;
