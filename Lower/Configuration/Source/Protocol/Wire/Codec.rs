//! # Protocol::Wire::Codec: the keys a handler reads off the wire
//!
//! ## Contract
//!
//! - `Fn::Fn(<Root>) -> Result<Vec<String>, Vec<String>>`: parses every `.rs`
//!   file under `Domain::Const` recursively in sorted path order through
//!   `Track::Syntax::Read`, falls back to the `Source::Const` file when that
//!   directory is absent, and returns, in first-seen order without repeats,
//!   the literal keys of `Parameters.get("<key>")` calls and the field names
//!   of `Parameters.<field>` accesses.
//! - `MUST` count only a literal first argument to `.get` and a receiver named
//!   `Parameters`.
//! - `Domain::Const` names the handler leaf directory and `Source::Const` the
//!   handler leaf file, both relative to Mountain's root.
//! - Refuses an unreadable or unparseable file (mechanism: `Result` from
//!   `Track::Syntax::Read`) and a handler that reads no key (mechanism: `match`
//!   on the empty list).
//!
//! ## Limits
//!
//! - Does not include dynamic keys or reads through another receiver.
//! - Does not check that the keys match an upstream parameter list.
//! - Records field-access names as written, without type or value checks.

pub mod Source;

pub mod Domain;

pub mod Fn;

pub mod Found;
