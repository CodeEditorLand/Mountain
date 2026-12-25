//! # CreateEffectForRequest::SCM::Transport: SCM Sky transport helpers
//!
//! ## Contract
//!
//! - `SkyRequest::Fn(&MountainEnvironment, &str, Value) -> Value`: sends one
//!   SCM UI request and returns its reply, falling back to `null` when Sky does
//!   not answer.
//! - `Command::Fn(&MountainEnvironment, &str, Value) -> Value`: sends one
//!   `sky://scm/command` UI request for an operation without a dedicated
//!   channel, tagging the payload with `op`.
//!
//! ## Limits
//!
//! - Both helpers swallow transport errors and return `null`.

/// Sky UI request helper.
#[path = "Transport/SkyRequest.rs"]
pub mod SkyRequest;

/// Sky SCM command helper.
#[path = "Transport/Command.rs"]
pub mod Command;
