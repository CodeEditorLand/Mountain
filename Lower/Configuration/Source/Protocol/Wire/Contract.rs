//! # Protocol::Wire::Contract: Mountain's wires against the caller's
//!
//! ## Contract
//!
//! - `Declared::Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: reads
//!   Cocoon's `Namespace.ts` and returns quoted `register_*_provider` names.
//! - `Fn::Fn(<Root>, <Provider>) -> Result<(Vec<String>, Vec<String>),
//!   Vec<String>>`: returns the Mountain-only wires and the caller-only wires.
//! - `MUST NOT` derive a wire name: the caller's spelling is read from quoted
//!   literals.
//! - Refuses an unreadable declaration file and an empty declaration set with
//!   `Err` naming the source (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - Matches only `register_` prefix and `_provider` suffix; other names are
//!   ignored.
//! - Reports the difference only; it does not decide which side is wrong.
//! - Does not verify that a shared wire name means the same behaviour.
//!
//! Because: contract drift is invisible from either file alone.

pub mod Source;

pub mod Declared;

pub mod Fn;
