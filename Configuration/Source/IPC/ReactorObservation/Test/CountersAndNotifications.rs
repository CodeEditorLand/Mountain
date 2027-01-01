//! # LibraryMountain::IPC::ReactorObservation::Test::CountersAndNotifications: delivered, failed and notification counters
//!
//! ## Contract
//!
//! - A successful request increments the routing ledger's `total` and
//!   `delivered` and not the notification counter.
//! - A failed request increments `failed`, the failure gap ring total and the
//!   failure ring; the retained failure carries the error byte length and
//!   static reason, never the raw error text.
//! - An event-like `Record::Invoke` increments `notifications` and still
//!   delivers; an explicit `Record::Notification` always increments
//!   `notifications`; a failed notification increments both `failed` and
//!   `notifications`.
//!
//! ## Limits
//!
//! - Shared `Runtime` counters can also move because of coverage fallback
//!   tests; ledger counters are asserted monotonically and per-surface
//!   statistics are asserted for unique synthetic commands.

use super::Serial;

use crate::IPC::ReactorObservation::{Record, Snapshot};

#[test]
fn Fn() {

	let _Guard = Serial();

	let Before = Snapshot::Fn();

	// Request success: delivered, not a notification.
	let Success = "ReactorObservationTest:request-success";

	Record::Invoke(Success, true, None);

	let AfterSuccess = Snapshot::Fn();

	assert!(AfterSuccess.total >= Before.total + 1);

	assert!(AfterSuccess.delivered >= Before.delivered + 1);

	assert_eq!(AfterSuccess.notifications, Before.notifications);

	assert_eq!(AfterSuccess.failure_gaps, Before.failure_gaps);

	let (_, Stats) = AfterSuccess
		.endpoints
		.iter()
		.find(|(Name, _)| Name == Success)
		.expect("success surface retained");

	assert_eq!(Stats.observations, 1);

	assert_eq!(Stats.delivered, 1);

	assert_eq!(Stats.failed, 0);

	// Request failure: failed in the ledger, gap plus metadata-only failure.
	let FailedCommand = "ReactorObservationTest:request-failure";

	let ErrorText = "secret token=abc123";

	Record::Invoke(FailedCommand, false, Some(ErrorText));

	let AfterFailure = Snapshot::Fn();

	assert!(AfterFailure.total >= AfterSuccess.total + 1);

	assert!(AfterFailure.failed >= AfterSuccess.failed + 1);

	assert_eq!(AfterFailure.failure_gaps, AfterSuccess.failure_gaps + 1);

	let (_, Stats) = AfterFailure
		.endpoints
		.iter()
		.find(|(Name, _)| Name == FailedCommand)
		.expect("failure surface retained");

	assert_eq!(Stats.observations, 1);

	assert_eq!(Stats.failed, 1);

	assert_eq!(Stats.delivered, 0);

	let Failed = AfterFailure
		.failures
		.iter()
		.rev()
		.find(|Entry| Entry.command == FailedCommand)
		.expect("failure record retained");

	assert_eq!(Failed.reason, "NativeIPCFailed");

	assert_eq!(Failed.error_bytes, ErrorText.len());

	let Debug = format!("{:?}", Failed);

	assert!(!Debug.contains("secret"));

	assert!(!Debug.contains("abc123"));

	// Event-like invocation through Record::Invoke is a delivered notification.
	let Event = "ReactorObservationTest:onDidChange";

	Record::Invoke(Event, true, None);

	let AfterEvent = Snapshot::Fn();

	assert!(AfterEvent.total >= AfterFailure.total + 1);

	assert!(AfterEvent.delivered >= AfterFailure.delivered + 1);

	assert_eq!(AfterEvent.notifications, AfterFailure.notifications + 1);

	let (_, Stats) = AfterEvent
		.endpoints
		.iter()
		.find(|(Name, _)| Name == Event)
		.expect("event surface retained");

	assert_eq!(Stats.delivered, 1);

	// Explicit notification success.
	let Notification = "ReactorObservationTest:explicit-notification";

	Record::Notification(Notification, true);

	let AfterNotification = Snapshot::Fn();

	assert!(AfterNotification.total >= AfterEvent.total + 1);

	assert!(AfterNotification.delivered >= AfterEvent.delivered + 1);

	assert_eq!(AfterNotification.notifications, AfterEvent.notifications + 1);

	assert_eq!(AfterNotification.failure_gaps, AfterEvent.failure_gaps);

	let (_, Stats) = AfterNotification
		.endpoints
		.iter()
		.find(|(Name, _)| Name == Notification)
		.expect("notification surface retained");

	assert_eq!(Stats.delivered, 1);

	// Explicit notification failure.
	let FailedNotification = "ReactorObservationTest:failed-notification";

	Record::Notification(FailedNotification, false);

	let AfterFailedNotification = Snapshot::Fn();

	assert!(AfterFailedNotification.total >= AfterNotification.total + 1);

	assert!(AfterFailedNotification.failed >= AfterNotification.failed + 1);

	assert_eq!(
		AfterFailedNotification.notifications,

		AfterNotification.notifications + 1
	);

	assert_eq!(
		AfterFailedNotification.failure_gaps,

		AfterNotification.failure_gaps + 1
	);

	let (_, Stats) = AfterFailedNotification
		.endpoints
		.iter()
		.find(|(Name, _)| Name == FailedNotification)
		.expect("failed notification surface retained");

	assert_eq!(Stats.failed, 1);

	let Failed = AfterFailedNotification
		.failures
		.iter()
		.rev()
		.find(|Entry| Entry.command == FailedNotification)
		.expect("failed notification record retained");

	assert_eq!(Failed.reason, "NativeIPCFailed");

	assert_eq!(Failed.error_bytes, 0);
}
