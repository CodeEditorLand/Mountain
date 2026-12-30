//! # TrackTest: the derivation, against this tree
//!
//! ## Contract
//!
//! - Suite over `Track::Pipeline::Derive` and its readers against Mountain's
//!   real tree: asserts the 29-domain dispatch sequence, Shim as the only
//!   declining domain, the `LanguageFeatures` registration predicate, the
//!   claims-derived predicates read from `Store::Upstream::EffectClaim` in
//!   `Target/Knowledge.redb`, the
//!   37 provider rows in source order, the proven findings, emitted Rust
//!   determinism and input list, the observation export, upstream capability
//!   and codec binding, stat realisations, Cocoon delegation surface,
//!   reachability, predicate forms and exact extraction, plus fixture refusals
//!   for declining mismatches and malformed registration or claim rows.
//! - `MUST` fail when the tree's dispatch source changes shape without the
//!   derived model following: counts are asserted with names and order
//!   (mechanism: `assert_eq!` on derived fields).
//! - `MUST` assert the proven findings by domain and subject, so repairing one
//!   is a visible edit here (mechanism: `Named` assertions on `Model.Finding`).
//! - Refuses a derivation that reads a file it does not declare by asserting
//!   the input list contains each source (mechanism: `assert!` on
//!   `First.Input`).
//!
//! ## Limits
//!
//! - Whole-tree assertions depend on the current tree; a domain, wire or
//!   finding added, removed or reordered fails the suite by design.
//! - Capability, file-type, contract and semantic-identity tests return early
//!   when the pinned Editor checkout or caller contract source is absent.
//! - The channel reconciliation pins a declared count and treats dispatch names
//!   as structurally extracted literal and vocabulary-constant arms, not a
//!   proven set difference.
//!
//! Test harness: the shared fixtures live under `Support`; each test is one
//! leaf under its domain category.

pub mod Support;

pub mod Derivation;

pub mod Declaration;

pub mod Predicate;

pub mod Reachability;

pub mod Observation;

pub mod Protocol;
