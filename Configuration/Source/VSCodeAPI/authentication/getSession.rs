//! # VSCodeAPI::authentication::getSession: the authentication.getSession tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/authentication/getSession`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/authentication/getSession`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the Cocoon ExtHostAuthentication getSession proxy instruction.
//! - `authenticationgetSession` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `authenticationgetSession` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication/
//! CreateEffect.rs: 42-71.

/// `authenticationgetSession` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct authenticationgetSession;

#[path = "getSession/Contract.rs"]
pub mod Contract;

#[path = "getSession/Effect.rs"]
pub mod Effect;

#[path = "getSession/ImplSurface.rs"]
pub mod ImplSurface;
