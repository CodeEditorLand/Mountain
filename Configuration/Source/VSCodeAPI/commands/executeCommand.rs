//! # VSCodeAPI::commands::executeCommand: the commands.executeCommand tile
//!
//! ## Contract
//!
//! - `Contract::TILE::Const`: `Mountain/VSCodeAPI/commands/executeCommand`.
//! - `Contract::SURFACE::Const`: `VSCodeAPI/commands/executeCommand`.
//! - `Contract::EVIDENCE::Const`: the borrowed Mountain source rows (file,
//!   symbol, line).
//! - `Effect::Resolve::Fn(Args) -> Result<String, String>`: parses JSON call
//!   arguments (`{"command": id, "args": args}`, `{"commandId": id,
//!   "arguments": args}` or `[id, args]`) and returns the execute instruction
//!   `{"provider":"Command:ExecuteCommand","command":id,"args":args,"fallback":
//!   {"target":"ExtHostCommands","method":"ExecuteContributedCommand","params":
//!   [id,args],"timeoutMs":30000}}`.
//! - `commandsexecuteCommandRow` (`ImplSurface`) implements
//!   `Surface::Projection::Contract::Surface` under `Surface_Generated`:
//!   `Handle(Args)` delegates to `Effect::Resolve::Fn`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not run the executor nor proxy to Cocoon; the
//!   caller owns `RunTime.Environment` and performs both.
//! - `Handle` and `commandsexecuteCommandRow` exist only with
//!   `Surface_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/Track/Effect/CreateEffectForRequest/Commands/
//! CreateEffect.rs: 53-119` (`CreateEffect`, `executeCommand` arm: id/args
//! extraction and the `CommandNotFound` fallback to Cocoon
//! `ExtHostCommands.ExecuteContributedCommand` with a 30 s timeout) and
//! `Configuration/Source/Command/Relay.rs:53` (`ICommandService.
//! executeCommand`).

/// `commandsexecuteCommandRow` implementation of the generated `Surface`
/// contract.
#[cfg(feature = "Surface_Generated")]
pub struct commandsexecuteCommandRow;

#[path = "executeCommand/Contract.rs"]
pub mod Contract;

#[path = "executeCommand/Effect.rs"]
pub mod Effect;

#[path = "executeCommand/ImplSurface.rs"]
pub mod ImplSurface;
