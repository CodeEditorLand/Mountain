//! # Protocol::Wire::Encoding: the keys one wire representation emits
//!
//! ## Contract
//!
//! - `Fn::Fn(<Root>) -> Result<Vec<String>, Vec<String>>`: parses
//!   `MetadataEncoding.rs` through `Track::Syntax::Read`, walks every macro
//!   invocation token tree at any depth, and returns string-literal keys
//!   followed by `:` in source order.
//! - `MUST` count only a string literal token followed by `:`; nested groups
//!   are descended into.
//! - Refuses an unreadable or unparseable file (`Track::Syntax::Read` `Result`)
//!   and no key found (mechanism: `match` on the empty list).
//!
//! ## Limits
//!
//! - Token scan, not a full parser: it reads every macro invocation, not only
//!   `json!`, and may include keys that are not part of an object literal.
//! - Does not verify that the keys match a decoder or that values match.

pub mod Source;

pub mod Fn;

pub mod Found;

pub mod Keys;
