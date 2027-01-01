//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService: OTel telemetry service
//!
//! ## Contract
//!
//! - `TelemetryTelemetryService` holds the captured dev OTLP gate and the
//!   runtime consent decision; each method lives in its own child module: `New`
//!   (`new() -> Self`) captures the gate from
//!   `Common::Telemetry::Allowed::OTLP::Fn()` with consent `Off`, `WithConsent`
//!   builds a handle carrying a runtime consent decision, `ImplDefault`
//!   delegates to `new`, `Enabled` reports the dev gate, and `RecordEvent`,
//!   `RecordMetric` and `RecordSpan` deliver the payload off-device through
//!   `Common::Telemetry::Delivery` (gated by the handle consent and the runtime
//!   `Capture`/`Emit` gates) and log it through the `telemetry` dev-log tag
//!   when the dev gate is open; they are a silent no-op when both paths are
//!   closed. With the `Telemetry` feature, `RecordEvent` and `RecordSpan` also
//!   forward to the `Diagnostics::Emit` OTLP emitters when the dev gate is
//!   open. With the `Telemetry` feature, `RecordMetric` forwards to
//!   `Diagnostics::Emit::EmitMetric`.
//! - Refuses every path when the gates are closed (mechanism: early return on
//!   `Enabled` for the dev path and `Telemetry::Delivery` for the remote path).
//!
//! ## Limits
//!
//! - Does not open an OTLP connection or send HTTP itself: delivery is owned by
//!   the `Common::Telemetry::Delivery` / `EmitOTLPSpan::Send` pipe and still
//!   depends on the runtime `Capture` and `Emit` gates; the dev log path
//!   depends on the `Telemetry` feature, debug assertions and the build-time
//!   `Capture`/`OTLP` constants.
//! - `RecordSpan` uses the emission time as the OTLP end timestamp; the DTO's
//!   `end_time` is carried as a span attribute.
//! - A later change to `Capture`/`Emit` is not observed: the dev gate is cached
//!   on the handle; the runtime `Capture`/`Emit` gates behind
//!   `Telemetry::Delivery` are read from the process-cached telemetry
//!   configuration.
//! - Does not validate metric names, counts, sums or span identifiers.

/// OTel telemetry service handle.
#[derive(Clone)]
pub struct TelemetryTelemetryService {
	/// Whether the dev OTLP gate was open when this handle was constructed.
	Enabled: bool,

	/// The runtime consent decision for off-device delivery.
	Consent: Common::Telemetry::Consent::TelemetryConsentRow,
}

pub mod New;

pub mod WithConsent;

pub mod Enabled;

pub mod RecordEvent;

pub mod RecordMetric;

pub mod RecordSpan;

pub mod ImplDefault;
