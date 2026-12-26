//! # LibraryMountain::Binary::Host::SingleInstance::Startup::IsQueryFlag: CLI query predicate
//!
//! ## Contract
//!
//! - `Fn(<Token>) -> bool`: true for `--help`, `-h`, `--version`, `-V` and
//!   `help`.
//!
//! ## Limits
//!
//! - Fixed list; no other query flags are recognised.

/// Whether a token is a CLI query that must run locally, not be forwarded.
pub(super) fn Fn(Token:&str) -> bool {

	matches!(Token, "--help" | "-h" | "--version" | "-V" | "help")
}
