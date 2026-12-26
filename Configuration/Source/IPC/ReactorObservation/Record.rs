//! # LibraryMountain::IPC::ReactorObservation::Record: native outcome entry points
//!
//! ## Contract
//!
//! - `Invoke(command, succeeded, error)` records one native invocation outcome.
//!   `command` is classified as a notification through `Classify::Fn` so
//!   event-like invocations are counted as notifications; `error` is used only
//!   for its byte length on failure and is never stored.
//! - `Notification(command, succeeded)` records one explicit notification
//!   outcome (the envelope receive path), always counting it as a notification.
//! - Neither function panics, allocates unbounded memory, or changes the
//!   caller's `Result`.
//!
//! ## Limits
//!
//! - Fire-and-forget observations: the outcome is whatever the caller passes;
//!   nothing is retried or re-dispatched.
//! - Error text is not retained; see `Failure`.

use super::{Classify, State};

/// Record the outcome of one native invocation.
pub fn Invoke(command:&str, succeeded:bool, error:Option<&str>) {
	State::Observe(command, Classify::Fn(command), succeeded, error);
}

/// Record the outcome of one native notification or event delivery.
pub fn Notification(command:&str, succeeded:bool) {
	State::Observe(command, true, succeeded, None);
}
