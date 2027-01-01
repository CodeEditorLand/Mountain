//! # VSCodeAPI::env::asExternalUri: the env.asExternalUri tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/env/asExternalUri`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/env/asExternalUri`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   echoes the first URI argument unchanged (JSON null when absent). This is
//!   the pure manual-tile decision only; it has no `MountainEnvironment`/tunnel
//!   state and does not rewrite loopback URIs.
//! - `asExternalURI` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - Echo-only compatibility path: unlike the live `Window.AsExternalURI`
//!   (MainThread `$asExternalUri`), the
//!   `env:asExternalUri`/`env:resolveExternalUri` IPC handler and the
//!   generic-request `asExternalUri` provider, this tile does not resolve
//!   through `ResolveWithTunnel` and returns the first URI argument (or its
//!   JSON-null placeholder) verbatim; a loopback URI that needs a tunnel is not
//!   rewritten here.
//! - `Handle` and `asExternalURI` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI/
//! CreateEffect.rs:181.

/// `asExternalURI` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct asExternalURI;

#[path = "asExternalUri/Contract.rs"]
pub mod Contract;

#[path = "asExternalUri/Effect.rs"]
pub mod Effect;

#[path = "asExternalUri/ImplSurface.rs"]
pub mod ImplSurface;
