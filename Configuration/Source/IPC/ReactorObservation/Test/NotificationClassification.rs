//! # LibraryMountain::IPC::ReactorObservation::Test::NotificationClassification: event versus request names
//!
//! ## Contract
//!
//! - Telemetry namespaces (any namespace whose name contains `telemetry`,
//!   case-insensitive), logger event methods and event-like trailing method
//!   segments classify as notifications.
//! - Requests and unrecognized names classify as requests.
//! - `Classify::Fn` and `ReactorCoverage::Shape::IsNotification::Fn` both
//!   delegate to `IPC::Notification::Fn` in every build; with `ReactorCoverage`
//!   enabled the test also asserts they agree for every sample.
//!
//! ## Limits
//!
//! - Pure string classification; no Tauri, dispatcher or arguments involved.

use crate::IPC::ReactorObservation::Classify;

#[test]
fn Fn() {
	for Command in [
		"logger:log",
		"logger:info",
		"logger:debug",
		"logger:trace",
		"logger:warn",
		"logger:error",
		"logger:critical",
		"logger:flush",
		"logger:onDidChangeLogLevel",
		"logger:logLevelChanged",
		"log:info",
		"telemetry:event",
		"telemetryX:event",
		"telemetryAppender:append",
		"customEndpointTelemetry:send",
		"test:onDidChange",
		"test:onDidChangeFoo",
		"test:$onBar",
		"test:notify",
		"test:emitThing",
		"test:fireEvent",
		"test:visibilityChanged",
		"test:somethingEvent",
		"test:somethingNotification",
		"sky:model:contentChanged",
	] {
		assert!(Classify::Fn(Command), "{Command} should be a notification");
	}

	for Command in [
		"file:readFile",
		"storage:get",
		"ReactorObservationTest:request",
		"ReactorObservationTest:unlisted-command",
		"telemetrX:event",
		"logX:info",
		"logger:getLevel",
		"test:changed",
		"test:notified",
		"test:event",
		"test:notification",
	] {
		assert!(!Classify::Fn(Command), "{Command} should be a request");
	}

	#[cfg(feature = "ReactorCoverage")]
	for Command in [
		"logger:log",
		"logger:getLevel",
		"telemetry:event",
		"telemetryX:event",
		"telemetrX:event",
		"test:onDidChange",
		"test:visibilityChanged",
		"file:readFile",
		"ReactorObservationTest:request",
		"sky:editor:selectionChanged",
	] {
		assert_eq!(
			Classify::Fn(Command),
			crate::IPC::ReactorCoverage::Shape::IsNotification::Fn(Command),
			"{Command} disagrees with ReactorCoverage::Shape::IsNotification"
		);
	}
}
