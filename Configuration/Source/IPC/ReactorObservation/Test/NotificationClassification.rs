//! # LibraryMountain::IPC::ReactorObservation::Test::NotificationClassification: event versus request names
//!
//! ## Contract
//!
//! - Telemetry namespaces (any namespace whose name contains `telemetry`,
//!   case-insensitive), logger event methods and event-like trailing method
//!   segments classify as notifications.
//! - Requests and unrecognized names classify as requests.
//! - The test exercises `IPC::Notification::Fn` directly; the retired
//!   ReactorObservation/ReactorCoverage wrappers no longer exist.
//!
//! ## Limits
//!
//! - Pure string classification; no Tauri, dispatcher or arguments involved.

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
		assert!(crate::IPC::Notification::Fn(Command), "{Command} should be a notification");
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
		assert!(!crate::IPC::Notification::Fn(Command), "{Command} should be a request");
	}


}
