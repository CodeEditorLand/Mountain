//! # LibraryMountain::RPC::ReactorRPC::Notification: notification degradation accounting
//!
//! ## Contract
//!
//! - `Delivered(method)` MUST record a handled notification as `Delivered`.
//! - `Degraded(method)` MUST record a handled notification whose handler cannot
//!   report failure as an explicit `DegradedNotification` without adding a gap
//!   entry.
//! - `Unknown(method)` MUST record an unknown method as `Unknown` (ledger
//!   `Degraded` plus gap ring `unknown-notification`) or `Gap` when the
//!   compiled facts classify it as a generated gap, and MUST still return
//!   `Ok(Empty)` so the fire-and-forget frame is acknowledged.
//! - `StateChanging(method, result)` MUST record `Delivered` on `Ok(())`, and
//!   on `Err` MUST record `Failed` and return
//!   `Err(Status::internal("Notification '<method>' failed: <error>"))` so a
//!   state-changing failure is never silently swallowed.
//! - `IsStateChanging(method)` MUST be true for the notification names whose
//!   handlers mutate durable state; the set is the generated
//!   `HandlerRegistry::STATE_CHANGING_NOTIFICATIONS` table derived from the
//!   GenericNotification dispatcher result signatures and the generated RPC
//!   method facts, never a hand list.
//!
//! ## Limits
//!
//! - Notifications are fire-and-forget: the channel read pump discards the
//!   returned `Result`, but the failed/degraded outcome is still recorded in
//!   the bounded registry and the unary RPC caller receives the `Status` error.
//! - `StateChanging` covers handlers that return a `Result` (`storeSecret`,
//!   `deleteSecret`, `writeFile`). Handlers whose signatures return `()`
//!   (`registerCommand`, `unregisterCommand` and the SCM registration handlers)
//!   cannot report a failure to the dispatcher; the command and SCM
//!   registration notifications are recorded as explicit `DegradedNotification`
//!   instead of claiming verified delivery.

use std::fmt::Display;

use tonic::{Response, Status};

use Vine::Generated::Empty;

use super::{Classify::Kind, Observe::Outcome};

/// Methods whose notification handler mutates durable state, derived from the
/// generated `HandlerRegistry::STATE_CHANGING_NOTIFICATIONS` table (Maintain
/// Codegen Sync derives it from the GenericNotification dispatcher result
/// signatures and the generated RPC method facts; no hand list).
pub const STATE_CHANGING:&[&str] =
	crate::IPC::Generated::HandlerRegistry::STATE_CHANGING_NOTIFICATIONS;

/// Whether `method` names a state-changing notification.
pub fn IsStateChanging(method:&str) -> bool { STATE_CHANGING.contains(&method) }

/// Build the normal notification acknowledgement.
fn Ack() -> Result<Response<Empty>, Status> { Ok(Response::new(Empty {})) }

/// Record a handled notification acknowledged normally.
pub fn Delivered(method:&str) {

	let classification = super::Classify::Notification(method, true);

	super::Observe::Shared().RecordNotification(
		method,

		classification,

		Outcome::Delivered,
	);
}

/// Record a known notification whose handler signature cannot report failure
/// as explicitly degraded/unverified.
pub fn Degraded(method:&str) {

	let classification = super::Classify::Notification(method, true);

	super::Observe::Shared().RecordNotification(
		method,

		classification,

		Outcome::DegradedNotification,
	);
}

/// Record an unknown notification as a bounded degradation/gap and still
/// acknowledge the fire-and-forget frame.
pub fn Unknown(method:&str) -> Result<Response<Empty>, Status> {

	let classification = super::Classify::Notification(method, false);

	let outcome = if classification.kind == Kind::Gap {
		Outcome::Gap
	} else {
		Outcome::Unknown
	};

	super::Observe::Shared().RecordNotification(
		method,

		classification,

		outcome,
	);

	Ack()
}

/// Record and propagate a state-changing notification handler result.
pub fn StateChanging<E:Display>(
	method:&str,

	result:Result<(), E>,
) -> Result<Response<Empty>, Status> {

	let classification = super::Classify::Notification(method, true);

	match result {
		Ok(()) => {
			super::Observe::Shared().RecordNotification(
				method,

				classification,

				Outcome::Delivered,
			);

			Ack()
		},

		Err(error) => {
			super::Observe::Shared().RecordNotification(
				method,

				classification,

				Outcome::Failed,
			);

			Err(Status::internal(format!(
				"Notification '{}' failed: {}",

				method, error
			)))
		},
	}
}
