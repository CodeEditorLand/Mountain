//! # VSCodeAPI::scm::createSourceControl: the scm.createSourceControl tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/scm/createSourceControl`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/scm/createSourceControl`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the SCM:CreateSourceControl instruction with the resource
//!   argument.
//! - `scmcreateSourceControl` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `scmcreateSourceControl` exist only with `Surface_Generated`.
//!
//! Because: the pure decision is the only Mountain-side piece of the former
//! SCM Track tile; provider and resource state are owned by the stock
//! `MainThreadSCM` renderer contract.

/// `scmcreateSourceControl` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct scmcreateSourceControl;

#[path = "createSourceControl/Contract.rs"]
pub mod Contract;

#[path = "createSourceControl/Effect.rs"]
pub mod Effect;

#[path = "createSourceControl/ImplSurface.rs"]
pub mod ImplSurface;
