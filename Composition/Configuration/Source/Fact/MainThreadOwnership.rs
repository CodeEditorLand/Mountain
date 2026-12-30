//! # MountainComposition::Fact::MainThreadOwnership: Mountain's generated MainThread ownership lookup
//!
//! ## Contract
//!
//! - `EmitMainThreadOwnership(&mut Build) -> Result<(), Box<dyn
//!   std::error::Error>>`: read the typed `Store::Derived::MainThreadProtocol`
//!   rows from `Target/Knowledge.redb` and write
//!   `Configuration/Generated/Rest/MainThreadOwnership.rs`.
//! - `Fn(At:&Path) -> Result<String, String>`: render a sorted `(key, owner,
//!   raw_relay, mountain_forward, side_effect)` table and the `Row(Method)`
//!   lookup the Mountain dispatcher consults before dispatch.
//! - `MUST` refuse a missing derived kind or a row without explicit
//!   `RawRelay`/`MountainForward`/`Guard`/`Origin` instead of defaulting.
//! - `MUST NOT` hand-maintain ownership rows; the MainThreadProtocol generator
//!   owns them and publishes the derived rows the build consumes.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitMainThreadOwnership` owns the path and
//!   write.

pub mod Facts;

pub mod File;

pub mod EmitMainThreadOwnership;

pub mod Require_Fact;

pub mod Fn;
