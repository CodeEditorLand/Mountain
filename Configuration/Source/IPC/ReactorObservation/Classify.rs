//! # LibraryMountain::IPC::ReactorObservation::Classify: notification heuristic
//!
//! ## Contract
//!
//! - `Fn(command)` returns `true` when `command` names an event/notification
//!   rather than a request.
//! - With `ReactorCoverage` enabled it delegates to
//!   `ReactorCoverage::Shape::IsNotification::Fn`, the single source of the
//!   heuristic.
//! - Without `ReactorCoverage` it mirrors the documented rules conservatively:
//!   a telemetry namespace (`telemetry`, `telemetryAppender`,
//!   `customEndpointTelemetry`), a logger event method on `logger`/`log`, or a
//!   trailing method segment that starts with `onDid`, `$on`, `notify`, `emit`
//!   or `fire`, or ends with `Changed`, `Event` or `Notification`.
//!
//! ## Limits
//!
//! - Name heuristic only; arguments are never inspected.
//! - Case-sensitive method matching.
//! - An unrecognized event name is treated as a request.

/// Telemetry namespaces whose methods are fire-and-forget events.
#[cfg(not(feature = "ReactorCoverage"))]
const NOTIFICATION_NAMESPACES:&[&str] =
	&["telemetry", "telemetryAppender", "customEndpointTelemetry"];

/// Logger methods that emit an event instead of answering a query.
#[cfg(not(feature = "ReactorCoverage"))]
const LOGGER_EVENT_METHODS:&[&str] = &[
	"log",

	"info",

	"debug",

	"trace",

	"warn",

	"error",

	"critical",

	"flush",

	"onDidChangeLogLevel",

	"logLevelChanged",
];

/// Whether `command` is an event/notification rather than a request.
pub fn Fn(command:&str) -> bool {

	#[cfg(feature = "ReactorCoverage")]
	{
		crate::IPC::ReactorCoverage::Shape::IsNotification::Fn(command)
	}

	#[cfg(not(feature = "ReactorCoverage"))]
	{
		Conservative(command)
	}
}

/// Mirror of `ReactorCoverage::Shape::IsNotification::Fn` for builds without
/// the coverage feature.
#[cfg(not(feature = "ReactorCoverage"))]
fn Conservative(command:&str) -> bool {

	let namespace =
		match command.find(|character| character == ':' || character == '.') {
			Some(index) => &command[..index],

			None => command,
		};

	let method =
		match command.rfind(|character| character == ':' || character == '.') {
			Some(index) => &command[index + 1..],

			None => command,
		};

	if NOTIFICATION_NAMESPACES.contains(&namespace) {
		return true;
	}

	if (namespace == "logger" || namespace == "log")

		&& LOGGER_EVENT_METHODS.contains(&method)

	{
		return true;
	}

	method.starts_with("onDid")

		|| method.starts_with("$on")

		|| method.starts_with("notify")

		|| method.starts_with("emit")

		|| method.starts_with("fire")

		|| method.ends_with("Changed")

		|| method.ends_with("Event")

		|| method.ends_with("Notification")
}
