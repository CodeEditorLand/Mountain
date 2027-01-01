//! # VSCodeAPI::commands::getCommands: the commands.getCommands tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/commands/getCommands`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/commands/getCommands`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: validates `Args` as
//!   JSON and returns the list instruction
//!   `{"provider":"Command:GetCommands"}`; argument payloads are ignored
//!   because `getCommands` takes no parameters.
//! - `commandsgetCommands` (`ImplSurface`) implements `Surface::Projection::Contract::Surface`
//!   under `Surface_Generated`: `Handle(Args)` delegates to
//!   `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not call `Executor::GetAllCommands`; the
//!   caller owns `RunTime.Environment` and performs the read.
//! - `Handle` and `commandsgetCommands` exist only with `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/Track/Effect/CreateEffectForRequest/Commands/
//! CreateEffect.rs: 120` (`Command.GetAll` returns
//! `provider.GetAllCommands()`), `Configuration/Source/Track/Effect/
//! CreateEffectForRequest/Commands/CreateEffect.rs: 126` (`getCommands` returns
//! `provider.GetAllCommands()`) and `Configuration/Source/RPC/CocoonService/
//! GenericRequest/Commands/ GetCommands.rs:22` (`Fn` calls
//! `Environment.GetAllCommands()`).

/// `commandsgetCommands` implementation of the generated `Surface` contract.
#[cfg(feature = "Surface_Generated")]
pub struct commandsgetCommands;

#[path = "getCommands/Contract.rs"]
pub mod Contract;

#[path = "getCommands/Effect.rs"]
pub mod Effect;

#[path = "getCommands/ImplSurface.rs"]
pub mod ImplSurface;
