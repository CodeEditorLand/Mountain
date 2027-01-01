//! # VSCodeAPI::window::createOutputChannel: the window.createOutputChannel tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/window/createOutputChannel`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/window/createOutputChannel`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses Args and
//!   returns the sky://output/create event instruction with the channel name.
//! - `windowcreateOutputChannel` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `windowcreateOutputChannel` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI/
//! CreateEffect.rs: 361-396.

/// `windowcreateOutputChannel` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct windowcreateOutputChannel;

#[path = "createOutputChannel/Contract.rs"]
pub mod Contract;

#[path = "createOutputChannel/Effect.rs"]
pub mod Effect;

#[path = "createOutputChannel/ImplSurface.rs"]
pub mod ImplSurface;
