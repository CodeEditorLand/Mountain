//! # MountainComposition::Fact::EffectClaims: Mountain's effect claim table from Rest
//!
//! ## Contract
//!
//! - `EmitEffectClaims(&mut Build) -> Result<(), Box<dyn std::error::Error>>`:
//!   read the typed `Store::Upstream::EffectClaim` rows from
//!   `Target/Knowledge.redb` (Rest's reflection of every
//!   `CreateEffectForRequest` domain's `Matches` predicate) and write
//!   `Configuration/Generated/Rest/EffectClaims.rs`.
//! - `Require_Fact(At:&Path) -> Result<(), String>`: refuse a missing store,
//!   naming it, so a build never silently reuses a stale generated module;
//!   delegates to the shared
//!   `MountainComposition::Pipeline::Require_Fact::Fn`.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module from the
//!   typed store rows: a `Rows` table, `Claims(Domain)` for the exact methods a
//!   domain claims, `Kinds(Domain)` for its `(method, kind)` pairs,
//!   `Matches(Domain, Method)` for the kind-aware domain predicate,
//!   `Claimed(MethodName)` for the dispatcher's pre-check and `Domain` for the
//!   first matching domain.
//! - `MUST` keep every wire name out of this file: only the store path and the
//!   row rendering are literals (mechanism: join over the typed rows).
//! - `MUST` refuse a missing store or fact instead of reusing a stale generated
//!   file (mechanism: `Require_Fact` returns `Err`, and `EmitEffectClaims`
//!   propagates it).
//! - Refuses a store that cannot be read (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not derive the claims itself; Rest owns the source scan.
//! - Does not verify the effect bodies; `CreateEffect` remains authored.

pub mod Facts;

pub mod File;

pub mod EmitEffectClaims;

pub mod Require_Fact;

pub mod Fn;
