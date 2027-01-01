//! # VSCodeAPI::authentication::getAccounts: the authentication.getAccounts tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/authentication/getAccounts`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/authentication/getAccounts`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the Cocoon ExtHostAuthentication getAccounts proxy instruction.
//! - `authenticationgetAccounts` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `authenticationgetAccounts` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication/
//! CreateEffect.rs: 73-96.

/// `authenticationgetAccounts` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct authenticationgetAccounts;

#[path = "getAccounts/Contract.rs"]
pub mod Contract;

#[path = "getAccounts/Effect.rs"]
pub mod Effect;

#[path = "getAccounts/ImplSurface.rs"]
pub mod ImplSurface;
