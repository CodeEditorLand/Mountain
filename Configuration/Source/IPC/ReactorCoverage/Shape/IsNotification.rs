//! # LibraryMountain::IPC::ReactorCoverage::Shape::IsNotification: event versus request heuristic
//!
//! ## Contract
//!
//! - `NOTIFICATION_NAMESPACES` lists telemetry event namespaces whose methods
//!   are fire-and-forget: `telemetry`, `telemetryAppender` and
//!   `customEndpointTelemetry`.
//! - `LOGGER_EVENT_METHODS` lists logger methods that emit an event rather than
//!   answer a query: `log`, `info`, `debug`, `trace`, `warn`, `error`,
//!   `critical`, `flush`, `onDidChangeLogLevel` and `logLevelChanged`.
//! - `Fn(command)` MUST be true when the namespace is a notification namespace,
//!   when a `logger`/`log` namespace uses a logger event method, or when the
//!   trailing method segment is event-like: starts with `onDid`, `$on`,
//!   `notify`, `emit` or `fire`, or ends with `Changed`, `Event` or
//!   `Notification`.
//! - Any other command is a request.
//!
//! ## Limits
//!
//! - A heuristic only: an unrecognized event name is treated as a request and
//!   is never discarded or delegated fire-and-forget unless another rule
//!   explicitly covers it.
//! - Case-sensitive method matching.

/// Telemetry event namespaces that are always notifications.
pub const NOTIFICATION_NAMESPACES:&[&str] =
	&["telemetry", "telemetryAppender", "customEndpointTelemetry"];

/// Logger methods that emit an event instead of answering a query.
pub const LOGGER_EVENT_METHODS:&[&str] = &[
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

	let (namespace, method) = super::Split::Fn(command);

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
