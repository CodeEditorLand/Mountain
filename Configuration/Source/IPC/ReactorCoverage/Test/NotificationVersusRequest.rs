//! # LibraryMountain::IPC::ReactorCoverage::Test::NotificationVersusRequest: event/request heuristics
//!
//! ## Contract
//!
//! - Logger event methods (`log`, `info`, `debug`, `trace`, `warn`, `error`,
//!   `critical`, `flush`) MUST be notifications; logger query/control methods
//!   (`getLevel`, `setLevel`, `registerLogger`) MUST be requests.
//! - Telemetry namespaces MUST be notifications.
//! - Event-like method names (`onDid*`, `*Changed`, `*Event`, `*Notification`)
//!   MUST be notifications; ordinary `namespace:method` calls MUST be requests.
//! - `Shape::Flags::Fn` MUST set exactly one of `NOTIFICATION`/`REQUEST`, plus
//!   `KNOWN` only for registered wires.
//!
//! ## Limits
//!
//! - Heuristic tests only; no network or sidecar is involved.

use Reactor::Coverage::{Decision, Flags};

use crate::IPC::ReactorCoverage::{Plan, Shape};

#[test]
fn Fn() {

	for command in [
		"logger:log",

		"logger:info",

		"logger:debug",

		"logger:trace",

		"logger:warn",

		"logger:error",

		"logger:critical",

		"logger:flush",
	] {
		assert!(
			Shape::IsNotification::Fn(command),

			"{} must be a notification",

			command
		);
	}

	for command in [
		"logger:getLevel",

		"logger:setLevel",

		"logger:registerLogger",

		"logger:deregisterLogger",

		"logger:getRegisteredLoggers",

		"logger:setVisibility",
	] {
		assert!(
			!Shape::IsNotification::Fn(command),

			"{} must be a request",

			command
		);
	}

	assert!(Shape::IsNotification::Fn("telemetry:log"));

	assert!(Shape::IsNotification::Fn("telemetryAppender:log"));

	assert!(Shape::IsNotification::Fn("customEndpointTelemetry:publicLog"));

	assert!(Shape::IsNotification::Fn("commands:onDidRegisterCommand"));

	assert!(Shape::IsNotification::Fn(
		"workspaces:onDidChangeWorkspaceFolders"
	));

	assert!(Shape::IsNotification::Fn("sky:editor:selectionChanged"));

	assert!(Shape::IsNotification::Fn("custom:notifyEvent"));

	assert!(Shape::IsNotification::Fn("custom:emitSomething"));

	assert!(Shape::IsNotification::Fn("custom:fireSomething"));

	assert!(Shape::IsNotification::Fn("custom:modelChanged"));

	assert!(Shape::IsNotification::Fn("custom:progressEvent"));

	assert!(Shape::IsNotification::Fn("custom:toastNotification"));

	assert!(!Shape::IsNotification::Fn("language:provideHover"));

	assert!(!Shape::IsNotification::Fn("file:stat"));

	assert!(!Shape::IsNotification::Fn("commands:execute"));

	// Notification flags.
	let notification = Shape::Flags::Fn("logger:log");

	assert!(notification.contains(Flags::NOTIFICATION));

	assert!(!notification.contains(Flags::REQUEST));

	assert!(notification.contains(Flags::KNOWN));

	// Request flags.
	let request = Shape::Flags::Fn("logger:getLevel");

	assert!(request.contains(Flags::REQUEST));

	assert!(!request.contains(Flags::NOTIFICATION));

	assert!(request.contains(Flags::KNOWN));

	// Unknown method flags.
	let unknown = Shape::Flags::Fn("totallyUnknown:method");

	assert!(unknown.contains(Flags::REQUEST));

	assert!(!unknown.contains(Flags::NOTIFICATION));

	assert!(!unknown.contains(Flags::KNOWN));

	// Split semantics.
	assert_eq!(
		Shape::Split::Fn("sky:editor:selectionChanged"),

		("sky", "selectionChanged")
	);

	assert_eq!(
		Shape::Split::Fn("localFilesystem.stat"),

		("localFilesystem", "stat")
	);

	assert_eq!(Shape::Split::Fn("bare"), ("bare", "bare"));

	// Both notification and request delegation classify Delegate; the flags
	// select the fire-and-forget notification path versus the request path.
	let plan = Plan::Current::Fn();

	let event = "language:onDidChangeSomething";

	assert_eq!(
		plan.classify(event, Shape::Flags::Fn(event)).decision(),

		Decision::Delegate
	);

	assert!(Shape::Flags::Fn(event).is_notification());

	let call = "language:provideHover";

	assert_eq!(
		plan.classify(call, Shape::Flags::Fn(call)).decision(),

		Decision::Delegate
	);

	assert!(Shape::Flags::Fn(call).is_request());
}
