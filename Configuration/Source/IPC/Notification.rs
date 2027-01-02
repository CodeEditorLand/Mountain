//! # LibraryMountain::IPC::Notification: the one notification-versus-request heuristic
//!
//! ## Contract
//!
//! - `Fn(command) -> bool`: true when `command` names a fire-and-forget
//!   event/notification rather than a request. It is the single owner of the
//!   heuristic every consumer calls directly (`ReactorObservation::Record`,
//!   `ReactorCoverage::Shape::Flags`, `ReactorCoverage::Dispatch::Alias`,
//!   `ReactorCoverage::Rules::Discard`, `ForwardToCocoon`); no wrapper or copy
//!   remains.
//! - A namespace whose name contains `telemetry` (case-insensitive, derived
//!   from the generated Common channel policy wires: `telemetryAppender`,
//!   `customEndpointTelemetry`, ...) is always a notification namespace; no
//!   telemetry namespace list is authored here.
//! - A `logger`/`log` namespace method is an event unless it is a logger
//!   control/query verb (`get*`, `set*`, `register*`, `deregister*`, `create*`,
//!   `dispose*`, `update*`, `remove*`, `add*`, `delete*`, `clear*`); the event
//!   methods (`log`, `info`, `debug`, `trace`, `warn`, `error`, `critical`,
//!   `flush`, ...) are derived from that rule instead of a hand list.
//! - The trailing method segment is event-like when it starts with `onDid`,
//!   `$on`, `notify`, `emit` or `fire`, or ends with `Changed`, `Event` or
//!   `Notification`.
//! - Any other command is a request.
//!
//! ## Limits
//!
//! - A heuristic only: an unrecognized event name is treated as a request and
//!   is never discarded or delegated fire-and-forget unless another rule
//!   explicitly covers it.
//! - Case-sensitive method matching; namespace matching is case-insensitive
//!   only for the telemetry prefix rule.

/// Whether `command` is an event/notification rather than a request.
pub fn Fn(command: &str) -> bool {
	let (namespace, method) = Split(command);

	if Is_Telemetry_Namespace(namespace) {
		return true;
	}

	if (namespace == "logger" || namespace == "log")
		&& Is_Logger_Event_Method(method)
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

/// Split `command` into its leading namespace and trailing method segment.
pub fn Split(command: &str) -> (&str, &str) {
	let namespace =
		match command.find(|character| character == ':' || character == '.') {
			Some(index) => &command[..index],

			None => command,
		};

	(
		namespace,
		match command.rfind(|character| character == ':' || character == '.') {
			Some(index) => &command[index + 1..],

			None => command,
		},
	)
}

/// Whether `namespace` is a telemetry namespace (any generated namespace whose
/// name contains `telemetry`).
pub fn Is_Telemetry_Namespace(namespace: &str) -> bool {
	namespace.to_ascii_lowercase().contains("telemetry")
}

/// Whether a `logger`/`log` method emits an event rather than answering a
/// control/query call.
pub fn Is_Logger_Event_Method(method: &str) -> bool {
	const CONTROL_PREFIXES: &[&str] = &[
		"get",
		"set",
		"register",
		"deregister",
		"create",
		"dispose",
		"update",
		"remove",
		"add",
		"delete",
		"clear",
	];

	!CONTROL_PREFIXES.iter().any(|prefix| method.starts_with(prefix))
}
