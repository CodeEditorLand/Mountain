//! # LibraryMountain::IPC::ReactorCoverage::Shape::IsNotification: event versus request heuristic
//!
//! ## Contract
//!
//! - `Fn(command)` MUST be true when `command` is an event/notification rather
//!   than a request; it delegates to `crate::IPC::Notification::Fn`, the single
//!   owner of the heuristic (telemetry namespaces, logger event methods and
//!   event-like method names), so coverage classification, observation and
//!   forwarding never diverge.
//! - Any other command is a request.
//!
//! ## Limits
//!
//! - A heuristic only: an unrecognized event name is treated as a request and
//!   is never discarded or delegated fire-and-forget unless another rule
//!   explicitly covers it.
//! - Case-sensitive method matching.

/// Whether `command` is an event/notification rather than a request.
pub fn Fn(command: &str) -> bool { crate::IPC::Notification::Fn(command) }
