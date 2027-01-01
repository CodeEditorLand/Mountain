//! # Track::Declaration::Table: the provider registration table, read from its declaration
//!
//! ## Contract
//!
//! - `Fn::Fn(Source) -> Result<Vec<Provider::ModelProvider>, String>`: finds
//!   the registration leaf's `Const` const (the `REGISTRATION` table), requires
//!   an array (or a reference to one) of `(wire,
//!   ProviderType::DTOProviderType::<Kind>)` pairs, and returns the rows in
//!   source order with `Realization` set to `CreateProviderEffect`.
//! - `MUST` read each row structurally from the parsed file, not from text
//!   (mechanism: `syn` expressions).
//! - Refuses a missing `Const` const (no `REGISTRATION` table), a value that is
//!   not an array, a row that is not a two-element tuple, a non-string wire, a
//!   provider path other than `ProviderType::DTOProviderType::<Kind>`, a
//!   duplicate wire, and an empty table by returning `Err` (mechanism: `Result`
//!   and `match`).
//!
//! ## Limits
//!
//! - Does not validate that the provider kind is an existing
//!   `ProviderType::DTOProviderType` variant; it records the final path segment
//!   as written.
//! - Does not check the const's type or visibility, and the first `Const` const
//!   found wins.
//! - Does not verify that the registration predicate accepts each row; `Derive`
//!   does.
//!
//! Because: the table is the single declaration of wire to provider kind, so
//! reading it structurally lets the derivation check every row against the
//! registration predicate.
//!
//! Implementation detail: `Constant` is private and used by `Fn` alone.

pub mod Fn;

pub mod Constant;
