//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Registration: command registration helpers
//!
//! ## Contract
//!
//! - Declares `RegisteredCommandIDsOf`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaf owns the command-id parsing.

/// Registered command-id reader.
#[path = "Registration/RegisteredCommandIDsOf.rs"]
pub mod RegisteredCommandIDsOf;
