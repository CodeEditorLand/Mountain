//! # VSCodeAPI::workspace::getConfiguration: the workspace.getConfiguration tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/workspace/getConfiguration`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/workspace/getConfiguration`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses JSON call
//!   arguments (`[key]`, `{"key": key}` or `{"0": key}`) and returns the read
//!   instruction
//!   `{"provider":"Configuration:GetConfigurationValue","key":key,"overrides":
//!   {}}`; an absent or `null` key returns the whole-configuration read
//!   (`"key":null`), matching the recorded observation `[] -> {}` for
//!   `workspace.getConfiguration()` with no section.
//! - `workspacegetConfiguration` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses a non-string key with `Configuration key must be a string` and
//!   non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not call the configuration provider; the
//!   caller owns `RunTime.Environment` and performs the read.
//! - `Handle` and `workspacegetConfiguration` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/IPC/WindServiceHandlers/Configuration/Get.rs:39-68`
//! (`Fn`, slot-0 key read through the `VSCodeAPI` tile and
//! `Configuration::Provider::Trait`) and routed at
//! `Configuration/Source/IPC/WindServiceHandlers/Configuration/Router.rs:81-94`
//! plus `Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs:3425`.

/// `workspacegetConfiguration` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct workspacegetConfiguration;

#[path = "getConfiguration/Contract.rs"]
pub mod Contract;

#[path = "getConfiguration/Effect.rs"]
pub mod Effect;

#[path = "getConfiguration/ImplSurface.rs"]
pub mod ImplSurface;
