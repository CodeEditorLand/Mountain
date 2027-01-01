//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::Telemetry: telemetry appender channels
//!
//! ## Contract
//!
//! - `Route(Command, Arguments, Environment) -> Option<Result<Value, String>>`
//!   derives the runtime consent decision (configured telemetry level from the
//!   environment configuration and the product document's `enableTelemetry`
//!   switch) and answers the telemetry appender channels:
//!   - `telemetryAppender:log(event)`: forwards the upstream `{ eventName, data
//!     }` payload to the `telemetry` dev log and buffers it in the bounded
//!     batch queue (`Common::Telemetry::Delivery::Enqueue`) as an `Error` kind
//!     when the data carries `isError: true`, else as `Usage`; when the queue
//!     is full the event is delivered directly through
//!     `Common::Telemetry::Delivery::Event` so no event is lost; acks
//!     `Telemetry:Logged`;
//!   - `telemetryAppender:flush()`: exports the queued batch through
//!     `Common::Telemetry::Delivery::Flush` (consent re-checked per event),
//!     flushes the shared Console OTLP pipe and acks `Telemetry:Flushed`;
//!   - `customEndpointTelemetry:publicLog(name, data)` and
//!     `customEndpointTelemetry:publicLogError(name, data)`: forward to the dev
//!     log and deliver as `Usage` / `Error` through the same sender; both the
//!     Land two-argument `(name, data)` shape and the upstream three-argument
//!     `(endpoint, name, data)` shape are accepted; acks
//!     `Telemetry:CustomEndpoint`;
//!   - unknown `telemetryAppender:*` / `customEndpointTelemetry:*` commands
//!     return `None`.
//! - `Handle(Command, Arguments, Consent)`: the same dispatch with an explicit
//!   consent decision, so callers and tests do not need a live environment.
//! - `MUST` never deliver when consent refuses the kind or the runtime
//!   `Capture`/`Emit` gates are closed: `Common::Telemetry::Delivery` owns the
//!   decision and returns `false` without sending.
//! - `MUST` keep the local `telemetry` dev-log line whatever the consent
//!   decision (mechanism: the `dev_log!` call before delivery).
//!
//! ## Limits
//!
//! - The batch queue is bounded (`Common::Telemetry::Delivery::QUEUE_LIMIT`);
//!   `telemetryAppender:flush` is the caller-driven drain that exports it.
//! - Delivery is fire-and-forget through the shared Console OTLP pipe: HTTP
//!   POSTs run on the transport thread with short timeouts and report no result
//!   back to the renderer.
//! - Span attributes are string-valued; object values are serialised as JSON
//!   text and `null` as the literal `null`.
//! - Reads the product document and the merged configuration synchronously per
//!   call; a setting written through another process is observed on the next
//!   call.

/// Dispatches one telemetry appender command for `Environment`, or `None` when
/// unknown.
pub fn Route(
	Command: &str,

	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Option<Result<Value, String>> {
	let Consent = ConsentOf(Environment);

	Handle(Command, Arguments, &Consent)
}

/// Dispatches one telemetry appender command with an explicit consent decision.
pub fn Handle(
	Command: &str,

	Arguments: &[Value],

	Consent: &TelemetryConsentRow,
) -> Option<Result<Value, String>> {
	match Command {
		"telemetryAppender:log" => {
			let Payload = Arguments.first();

			let Name = Payload
				.and_then(|Each| Each.get("eventName"))
				.and_then(Value::as_str)
				.unwrap_or("telemetryAppender");

			let Data = Payload.and_then(|Each| Each.get("data"));

			let Kind = match Data
				.and_then(|Each| Each.get("isError"))
				.and_then(Value::as_bool)
			{
				Some(true) => TelemetryKindEnum::Error,

				_ => TelemetryKindEnum::Usage,
			};

			dev_log!(
				"telemetry",
				"[Telemetry] log {} {}",
				Name,
				Data.unwrap_or(&Value::Null)
			);

			let Delivered = Enqueue(Kind, Name, Data, Consent);

			dev_log!("telemetry", "[Telemetry] log queued={}", Delivered);

			Some(Ack("Telemetry:Logged"))
		},

		"telemetryAppender:flush" => {
			let Exported = Common::Telemetry::Delivery::Flush(Consent);

			dev_log!("telemetry", "[Telemetry] flush exported={}", Exported);

			Console::Telemetry::Control::Flush::Fn();

			Some(Ack("Telemetry:Flushed"))
		},

		"customEndpointTelemetry:publicLog"
		| "customEndpointTelemetry:publicLogError" => {
			let Error = Command == "customEndpointTelemetry:publicLogError";

			let (Endpoint, Name, Data) = CustomEndpointPayload(Arguments);

			dev_log!(
				"telemetry",
				"[Telemetry] {} endpoint={} {} {}",
				Command.trim_start_matches("customEndpointTelemetry:"),
				Endpoint.as_deref().unwrap_or("<none>"),
				Name,
				Data.unwrap_or(&Value::Null)
			);

			let Delivered = Deliver(
				match Error {
					true => TelemetryKindEnum::Error,

					false => TelemetryKindEnum::Usage,
				},
				Name,
				Data,
				Endpoint.as_deref(),
				Consent,
			);

			dev_log!("telemetry", "[Telemetry] custom delivered={}", Delivered);

			Some(Ack("Telemetry:CustomEndpoint"))
		},

		_ => None,
	}
}

/// Reads the runtime consent decision: the configured telemetry level and the
/// product `enableTelemetry` switch (absent means enabled).
fn ConsentOf(Environment: &MountainEnvironment) -> TelemetryConsentRow {
	let Level = crate::Environment::MountainEnvironment::EnvironmentProvider::Configuration::TelemetryLevelOf::Fn(Environment);

	let Product_Enabled = crate::ExtensionManagement::ProductDocument::Fn()
		.and_then(|Product| {
			Product.get("enableTelemetry").and_then(Value::as_bool)
		})
		.unwrap_or(true);

	TelemetryConsentRow::From_Projection(Level, Product_Enabled)
}

/// Reads the custom-endpoint payload in the Land two-argument
/// `(name, data)` shape or the upstream three-argument
/// `(endpoint, name, data)` shape; returns `(endpoint id, event name, data)`.
fn CustomEndpointPayload(
	Arguments: &[Value],
) -> (Option<String>, &str, Option<&Value>) {
	let Upstream = Arguments
		.first()
		.and_then(|Each| Each.get("id"))
		.and_then(Value::as_str)
		.filter(|_| Arguments.len() >= 2);

	match Upstream {
		Some(Endpoint) => {
			(
				Some(Endpoint.to_string()),
				Arguments.get(1).and_then(Value::as_str).unwrap_or("<unnamed>"),
				Arguments.get(2),
			)
		},

		None => {
			(
				None,
				Arguments
					.first()
					.and_then(Value::as_str)
					.unwrap_or("<unnamed>"),
				Arguments.get(1),
			)
		},
	}
}

/// Buffers one event into the shared bounded batch queue, stringifying the
/// data object into OTLP attributes; when the queue is full the event is
/// delivered directly so no event is lost.
fn Enqueue(
	Kind: TelemetryKindEnum,

	Name: &str,

	Data: Option<&Value>,

	Consent: &TelemetryConsentRow,
) -> bool {
	let Owned =
		Common::Telemetry::Delivery::Properties(Data.unwrap_or(&Value::Null));

	let Attributes: Vec<(&str, &str)> = Owned
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	if Common::Telemetry::Delivery::Enqueue(Kind, Name, &Attributes, Consent) {
		return true;
	}

	Common::Telemetry::Delivery::Event(Kind, Name, &Attributes, Consent)
}

/// Delivers one event through the shared consent-gated sender, stringifying
/// the data object into OTLP attributes.
fn Deliver(
	Kind: TelemetryKindEnum,

	Name: &str,

	Data: Option<&Value>,

	Endpoint: Option<&str>,

	Consent: &TelemetryConsentRow,
) -> bool {
	let mut Owned =
		Common::Telemetry::Delivery::Properties(Data.unwrap_or(&Value::Null));

	if let Some(Endpoint) = Endpoint {
		Owned.push(("telemetry.endpoint".to_string(), Endpoint.to_string()));
	}

	let Attributes: Vec<(&str, &str)> = Owned
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	Common::Telemetry::Delivery::Event(Kind, Name, &Attributes, Consent)
}

/// Builds the discard ack row for one telemetry channel acknowledgement.
fn Ack(Reason: &str) -> Result<Value, String> {
	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(Reason),
	)
}

#[cfg(test)]
mod Test {
	#[test]
	fn Telemetry_Appender_Forwards_To_Log() {
		let Consent = TelemetryConsentRow::Off();

		assert!(
			Handle(
				"telemetryAppender:log",
				&[json!({ "eventName": "x" })],
				&Consent
			)
			.expect("log arm")
			.is_ok()
		);

		assert!(
			Handle("telemetryAppender:flush", &[], &Consent)
				.expect("flush arm")
				.is_ok()
		);

		assert!(
			Handle(
				"customEndpointTelemetry:publicLog",
				&[json!("name"), json!({ "k": 1 })],
				&Consent
			)
			.expect("public arm")
			.is_ok()
		);

		assert!(
			Handle(
				"customEndpointTelemetry:publicLogError",
				&[json!("err")],
				&Consent
			)
			.expect("error arm")
			.is_ok()
		);

		assert!(
			Handle(
				"customEndpointTelemetry:publicLog",
				&[
					json!({ "id": "debug", "aiKey": "k" }),
					json!("ev"),
					json!({ "a": 1 })
				],
				&Consent
			)
			.expect("upstream public arm")
			.is_ok()
		);

		assert!(Handle("telemetryAppender:unknown", &[], &Consent).is_none());

		assert!(
			Handle("customEndpointTelemetry:unknown", &[], &Consent).is_none()
		);
	}

	#[test]
	fn Custom_Endpoint_Reads_Both_Payload_Shapes() {
		let (Endpoint, Name, Data) = CustomEndpointPayload(&[
			json!({ "aiKey": "k", "id": "debug" }),
			json!("ev"),
			json!({ "a": 1 }),
		]);

		assert_eq!(Endpoint.as_deref(), Some("debug"));

		assert_eq!(Name, "ev");

		assert_eq!(Data, Some(&json!({ "a": 1 })));

		let (Endpoint, Name, Data) =
			CustomEndpointPayload(&[json!("ev"), json!({ "a": 1 })]);

		assert_eq!(Endpoint, None);

		assert_eq!(Name, "ev");

		assert_eq!(Data, Some(&json!({ "a": 1 })));

		let (_, Name, _) = CustomEndpointPayload(&[]);

		assert_eq!(Name, "<unnamed>");
	}

	#[test]
	fn Refused_Consent_Delivers_Nothing() {
		let Consent = TelemetryConsentRow::Off();

		assert!(!Deliver(
			TelemetryKindEnum::Usage,
			"x",
			Some(&json!({ "k": 1 })),
			None,
			&Consent
		));
	}

	use serde_json::json;

	use super::*;
}

use serde_json::Value;
use Common::Telemetry::Consent::{TelemetryConsentRow, TelemetryKindEnum};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
