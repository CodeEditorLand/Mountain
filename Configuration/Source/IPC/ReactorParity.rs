//! # LibraryMountain::IPC::ReactorParity: generative routing catalog and parity report
//!
//! ## Contract
//!
//! - The canonical schema plane is the single source of surface descriptors:
//!   `Catalog::Build()` projects every catalog entry from
//!   `ReactorSchema::Canonical::Current()` plus the provenance compiled with it
//!   by `ReactorSchema::Canonical::Provenance()`. It does not iterate the
//!   generated fact tables again.
//! - Provenance records which routing tables named an endpoint: Rest effect
//!   claims (`EffectClaim`), Generated RPC methods, dispatch rows, handler rows
//!   and gap rows (`RPCMethod`, `RPCDispatch`, `RPCHandler`, `RPCGap`), and
//!   `ReactorCommands` descriptors (`Descriptor`, gated behind
//!   `ReactorCommands`). RPC facts are compiled only with `Surface_Generated`.
//! - `Catalog::Current()` builds the catalog once per process behind
//!   `OnceLock`; `Catalog::available()` reports the capability set the
//!   descriptors declare available.
//! - Every endpoint is built with `Endpoint::requiring(Fidelity::Unverified)`
//!   so `Policy::Compatible()` accepts declared `Unverified` routes while
//!   `Policy::Parity()` demands `Equivalent` or better. Only descriptor native
//!   routes claim `Exact`; every generated route claims `Unverified`.
//! - `Catalog::summary()` returns the runtime parity report: totals, counts by
//!   source, strict and compatible `PlanReport`s, and the sorted structural gap
//!   names.
//! - `Cases::Fn()` still procedurally enumerates every live generated fact row
//!   as a raw `Case { endpoint, sources }` for generative coverage; the `Test`
//!   children loop over those cases and the live tables rather than
//!   hand-authoring one assertion per method.
//! - `Runtime` owns the process-wide health-aware `Router` and bounded
//!   observation ledger built from `Catalog::Current().plan()`.
//! - `MUST NOT` hand-maintain a list of methods: the canonical schema compiled
//!   from the generated tables is the only source of catalog endpoints.
//!
//! ## Limits
//!
//! - Fidelity is declared evidence, not proof: `Unverified` marks routes that
//!   exist but have not been behaviourally compared against the reference.
//! - Owners are metadata from the first contributing table; an endpoint claimed
//!   by several domains keeps the first non-empty owner.
//! - `Descriptor` contracts are inferred from the wire verb because the
//!   descriptor carries no mutation flag.
//! - A standalone `ReactorParity` build without the `ReactorSchema` feature
//!   falls back to the gated table-direct merge in `Catalog::Legacy`; every
//!   `ReactorBackend` and product build uses the canonical projection.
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
