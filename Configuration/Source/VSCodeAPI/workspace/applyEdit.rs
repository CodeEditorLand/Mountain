//! # VSCodeAPI::workspace::applyEdit: the workspace.applyEdit tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/applyEdit`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/applyEdit`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Relay::Fn(Args) -> Result<String, String>`: parses JSON call
//!   arguments (`{"uri": uri, "edits": [...]}`, `[{"uri": uri, "edits":
//!   [...]}]` or `[uri, edits]`) and returns the relay instruction
//!   `{"event":"sky://editor/applyEdits","payload":{"edits":edits,"uri":uri}}`;
//!   a missing URI becomes `""` and a missing edit list becomes `[]`.
//! - `workspaceapplyEdit` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Relay::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not emit the Tauri event; the caller owns the
//!   `AppHandle` and performs the emit.
//! - Does not convert a `WorkspaceEdit` DTO into per-URI edits; the caller
//!   supplies the already-normalized `{uri, edits}` shape the Cocoon handlers
//!   accept.
//! - `Handle` and `workspaceapplyEdit` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/CocoonService/Workspace/ApplyEdit.rs:32`
//! (`Fn` emits `sky://editor/applyEdits` with `{edits, uri}` and returns
//! `success: true`), `Configuration/Source/RPC/CocoonService/GenericRequest/
//! WindowDialogs/ApplyEdit.rs:25` (same emit for the generic `applyEdit`
//! route) and `Configuration/Source/Track/Effect/CreateEffectForRequest/
//! Workspace/CreateEffect.rs:85` (`sky://workspace/applyEdit` round-trip for
//! the bare `applyEdit` method).

/// `workspaceapplyEdit` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspaceapplyEdit;

#[path = "applyEdit/Contract.rs"]
pub mod Contract;

#[path = "applyEdit/Effect.rs"]
pub mod Effect;

#[path = "applyEdit/ImplSurface.rs"]
pub mod ImplSurface;
