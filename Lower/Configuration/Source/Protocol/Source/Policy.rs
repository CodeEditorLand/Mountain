//! # Protocol::Source::Policy: the numeric values that govern runtime behaviour
//!
//! ## Contract
//!
//! - `Call::Const`: the call names whose numeric first argument is a runtime
//!   policy.
//! - `Fn::Fn(Root) -> Result<Vec<Struct::SourcePolicy>, Vec<String>>`: walks
//!   every `.rs` file under `Configuration/Source` and records each call named
//!   in `Call::Const` whose first argument is a bare decimal literal.
//! - `MUST` record only a literal first argument: an argument whose token text
//!   is not all digits and underscores is skipped (mechanism: `match`).
//! - Refuses an empty inventory by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - States the call and the literal; it does not say what the value should be.
//! - Records the first argument only, and only when it is a decimal integer.
//! - Files that cannot be read or parsed are skipped silently.
//!
//! Implementation detail: `Collector` is private and used by `Fn` alone.

pub mod Call;

pub mod Struct;

pub mod Fn;

pub mod Collector;
