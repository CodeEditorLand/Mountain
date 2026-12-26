//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Matches: command method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `executeCommand`, `Command.Execute`,
//!   `Command.GetAll` and the MainThread command methods `registerCommand`,
//!   `unregisterCommand`, `getCommands` and `fireCommandActivationEvent`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is one of the command methods.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Commands").contains(&MethodName)
}
