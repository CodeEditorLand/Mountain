//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Registration: command registration helpers
//!
//! ## Contract
//!
//! - Declares `RegisteredCommandIDsOf`, `EmitRegisteredCommand` and
//!   `EmitUnregisteredCommand`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own command-id parsing and the
//!   best-effort Sky mirror.

/// Registered command-id reader.
#[path = "Registration/RegisteredCommandIDsOf.rs"]
pub mod RegisteredCommandIDsOf;

/// Renderer mirror for a registered command.
#[path = "Registration/EmitRegisteredCommand.rs"]
pub mod EmitRegisteredCommand;

/// Renderer mirror for an unregistered command.
#[path = "Registration/EmitUnregisteredCommand.rs"]
pub mod EmitUnregisteredCommand;
