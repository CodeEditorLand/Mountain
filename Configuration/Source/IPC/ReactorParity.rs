//! # LibraryMountain::IPC::ReactorParity: generative routing catalog and parity report
//!
//! ## Contract
//!
//! - `Catalog::Build()` merges every compiled generated fact table into one
//!   immutable `Reactor::Routing::Plan` plus provenance: Rest effect claims
//!   (`EffectClaim`), Water RPC methods, dispatch rows, handler rows and gap
//!   rows (`RpcMethod`, `RpcDispatch`, `RpcHandler`, `RpcGap`), and
//!   `ReactorCommands` descriptors (`Descriptor`, gated behind
//!   `ReactorCommands`). RPC facts are compiled only with `Water_Generated`.
//! - `Catalog::Current()` builds the catalog once per process behind
//!   `OnceLock`; `Catalog::available()` reports the capability set the
//!   descriptors declare available.
//! - Every surface is built with `Surface::requiring(Fidelity::Unverified)` so
//!   `Policy::Compatible()` accepts declared `Unverified` routes while
//!   `Policy::Parity()` demands `Equivalent` or better. Only descriptor native
//!   routes claim `Exact`; every generated route claims `Unverified`.
//! - `Catalog::summary()` returns the runtime parity report: totals, counts by
//!   source, strict and compatible `PlanReport`s, and the sorted structural gap
//!   names.
//! - `Cases::Fn()` procedurally enumerates every generated fact row as a `Case
//!   { surface, sources }`; the `Test` children loop over those cases and the
//!   live tables rather than hand-authoring one assertion per method.
//! - `Runtime` owns the process-wide health-aware `Router` and bounded
//!   observation ledger built from `Catalog::Current().plan()`.
//! - `MUST NOT` hand-maintain a list of methods: the generated tables are the
//!   only source of catalog surfaces.
//!
//! ## Limits
//!
//! - Fidelity is declared evidence, not proof: `Unverified` marks routes that
//!   exist but have not been behaviourally compared against the reference.
//! - Owners are metadata from the first contributing table; a surface claimed
//!   by several domains keeps the first non-empty owner.
//! - `Descriptor` contracts are inferred from the wire verb because the
//!   descriptor carries no mutation flag.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod Case;

pub mod Cases;

pub mod Catalog;

pub mod Entry;

pub mod Runtime;

pub mod Source;

pub mod Summary;

#[cfg(test)]
mod Test;
