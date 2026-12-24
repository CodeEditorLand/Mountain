//! # CreateEffectForRequest::Commands: the command methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `executeCommand`, `Command.Execute`,
//!   `Command.GetAll` and the MainThread command methods `registerCommand`,
//!   `unregisterCommand`, `getCommands` and `fireCommandActivationEvent`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `MUST` forward to Cocoon's `ExtHostCommands` `ExecuteContributedCommand`
//!   only when the executor reports `CommandNotFound`; other execution errors
//!   pass through unchanged.
//! - `Command.Execute` MUST send `$acceptCommandExecuted` to `cocoon-main` only
//!   when `TierCommandEventBroadcast` is `"On"` (default `"Off"`).
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Registers and unregisters commands in the Mountain registry and mirrors
//!   them to Sky on `sky://command/register` / `sky://command/unregister`.
//! - The `$acceptCommandExecuted` broadcast is best-effort: its notification
//!   result is discarded.
//! - This vanilla ext host has no `ExtHostCommands` proxy method for an
//!   executed-command event, so Cocoon's reverse bridge keeps
//!   `$acceptCommandExecuted` unmapped; only `$executeContributedCommand` and
//!   `$getContributedCommandMetadata` exist on the proxy.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Command method predicate.
#[path = "Commands/Matches.rs"]
pub mod Matches;

/// Command effect constructors.
#[path = "Commands/CreateEffect.rs"]
pub mod CreateEffect;

/// Parsed command invocation record.
#[path = "Commands/CommandInvocation.rs"]
pub mod CommandInvocation;

/// Command invocation parsing and execution helpers.
#[path = "Commands/Invocation.rs"]
pub mod Invocation;

/// Command registration helpers.
#[path = "Commands/Registration.rs"]
pub mod Registration;
