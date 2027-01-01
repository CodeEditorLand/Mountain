//! # LibraryMountain::IPC::ReactorObservation::Classify: notification heuristic
//!
//! ## Contract
//!
//! - `Fn(command)` returns `true` when `command` names an event/notification
//!   rather than a request.
//! - It delegates to `crate::IPC::Notification::Fn`, the single owner of the
//!   heuristic, in every build (with or without `ReactorCoverage`); no local
//!   copy of the telemetry/logger rules exists.
//!
//! ## Limits
//!
//! - Name heuristic only; arguments are never inspected.
//! - Case-sensitive method matching.
//! - An unrecognized event name is treated as a request.

/// Whether `command` is an event/notification rather than a request.
pub fn Fn(command: &str) -> bool { crate::IPC::Notification::Fn(command) }
