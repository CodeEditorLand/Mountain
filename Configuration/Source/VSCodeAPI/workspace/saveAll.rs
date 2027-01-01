//! # VSCodeAPI::workspace::saveAll: the workspace.saveAll tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/saveAll`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/saveAll`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Relay::Fn(Args) -> Result<String, String>`: parses JSON call
//!   arguments (`[includeUntitled]`, `{"includeUntitled": bool}` or `{"0":
//!   bool}`) and returns the relay instruction
//!   `{"event":"sky://editor/saveAll","payload":{"includeUntitled":bool}}`; a
//!   missing or non-boolean flag becomes `false`.
//! - `workspacesaveAll` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Relay::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not emit the Tauri event; the caller owns the
//!   `AppHandle` and performs the emit.
//! - Does not wait for documents to be written; delivery only.
//! - `Handle` and `workspacesaveAll` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/CocoonService/Workspace/SaveAll.rs:28`
//! (`Fn` emits `sky://editor/saveAll` with `{includeUntitled}` and returns
//! `success: true`), `Configuration/Source/RPC/CocoonService/GenericRequest/
//! WindowDialogs/SaveAll.rs:27` (same emit for the generic `saveAll` route)
//! and `Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace/
//! CreateEffect.rs: 532` (`saveAll` routes through `sky://workspace/saveAll`).

/// `workspacesaveAll` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspacesaveAll;

#[path = "saveAll/Contract.rs"]
pub mod Contract;

#[path = "saveAll/Effect.rs"]
pub mod Effect;

#[path = "saveAll/ImplSurface.rs"]
pub mod ImplSurface;
