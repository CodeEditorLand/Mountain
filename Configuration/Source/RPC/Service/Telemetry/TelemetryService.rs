//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService: OTEL telemetry service
//!
//! ## Contract
//!
//! - `Struct` holds the captured OTLP gate; each method lives in its own child
//!   module: `New` (`new() -> Self`) captures the gate from
//!   `Common::Telemetry::Allowed::OTLP::Fn()`, `ImplDefault` delegates to
//!   `new`, `Enabled` reports whether the gate is open, and `RecordEvent`,
//!   `RecordMetric` and `RecordSpan` log the payload through the `telemetry`
//!   dev-log tag when enabled and are a silent no-op when disabled.
//! - Refuses to emit when the gate is closed (mechanism: early return on
//!   `Enabled`).
//!
//! ## Limits
//!
//! - Does not open an OTLP connection or send HTTP: the gate is evaluated at
//!   construction, and an open gate currently means honest local logging, not
//!   collector delivery.
//! - A later change to `Capture`/`Emit` is not observed: the gate is cached on
//!   the handle.
//! - Does not validate metric names, counts, sums or span identifiers.

/// OTEL telemetry service handle.
#[derive(Clone)]
pub struct Struct {

	/// Whether the OTLP gate was open when this handle was constructed.
	Enabled:bool,
}

pub mod New;

pub mod Enabled;

pub mod RecordEvent;

pub mod RecordMetric;

pub mod RecordSpan;

pub mod ImplDefault;
