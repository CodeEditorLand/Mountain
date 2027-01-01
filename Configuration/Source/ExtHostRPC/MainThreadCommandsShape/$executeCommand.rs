//! # ExtHostRPC::MainThreadCommandsShape::executeCommand: the RPC dispatch tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`:
//!   `Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand`.
//! - `Contract::SURFACE::Const`:
//!   `ExtHostRPC/MainThreadCommandsShape/$executeCommand`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Resolve::Fn(Args) -> Result<String, String>` (under `Surface_Generated`):
//!   validates `Args` as JSON and delegates to
//!   `RPC::Family::Resolve::Fn("MainThreadCommandsShape", "$executeCommand")`,
//!   which classifies the surface through `RPC::Dispatch::Resolve_Method` and
//!   renders the outcome as JSON (`surface` is the method surface,
//!   `handlerSurface` the shape handler surface, plus
//!   `tile`/`provider`/`state`/`dispatch`, or `Gap`/`Discard` with their
//!   reason).
//! - `executeCommand` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Resolve::Fn`; `Args` is not read because the
//!   decision comes from the generated tables.
//!
//! ## Limits
//!
//! - Pure classification only: it executes no handler and builds no payload.
//! - `Resolve` and `executeCommand` exist only with `Surface_Generated` (the
//!   generated dispatch tables and `RPC::Dispatch` are gated by the same
//!   feature).
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/Generated/Dispatch/Resolve_Method.rs:8`
//! (`Resolve_Method`) and the generated compact dispatch table
//! `Configuration/Generated/Surface/RPC.rs:3078`
//! (`DISPATCH_SURFACE` column entry for
//! `ExtHostRPC/MainThreadCommandsShape/$executeCommand`).

/// Tile implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct executeCommand;

#[path = "$executeCommand/Contract.rs"]
pub mod Contract;

#[path = "$executeCommand/ImplSurface.rs"]
pub mod ImplSurface;

#[path = "$executeCommand/Resolve.rs"]
pub mod Resolve;
