//! # VSCodeAPI::env::remoteName: the env.remoteName tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/remoteName`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/remoteName`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates Args as
//!   JSON and returns the remote name from `RemoteAuthority::Name` (the
//!   authority prefix before the first `+`, upstream `getRemoteName`), or JSON
//!   null when no remote authority is configured.
//! - `envremoteName` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - Reads the process environment through `RemoteAuthority::Authority`; there
//!   is no runtime remote-name setter, and the stock extension host derives the
//!   same value from `initData.remote.authority`.
//! - `Handle` and `envremoteName` exist only with `Surface_Generated`.
//!
//! Because: upstream `vscode.env.remoteName` is `getRemoteName(authority)`; the
//! authority comes from `RemoteAuthority::Authority`.

/// `envremoteName` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct envremoteName;

#[path = "remoteName/Contract.rs"]
pub mod Contract;

#[path = "remoteName/Effect.rs"]
pub mod Effect;

#[path = "remoteName/ImplSurface.rs"]
pub mod ImplSurface;
