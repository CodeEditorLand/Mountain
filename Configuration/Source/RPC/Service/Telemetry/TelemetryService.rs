//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService: OTel telemetry service
//!
//! ## Contract
//!
//! - `Struct` holds the captured OTLP gate; each method lives in its own child
//!   module: `New` (`new() -> Self`) captures the gate from
//!   `Common::Telemetry::Allowed::OTLP::Fn()`, `ImplDefault` delegates to
//!   `new`, `Enabled` reports whether the gate is open, and `RecordEvent`,
//!   `RecordMetric` and `RecordSpan` log the payload through the `telemetry`
//!   dev-log tag when enabled and are a silent no-op when disabled. With the
//!   `Telemetry` feature, `RecordEvent` and `RecordSpan` also forward to the
//!   `Diagnostics::Emit` OTLP emitters. With the `Telemetry` feature,
//!   `RecordMetric` forwards to `Diagnostics::Emit::EmitMetric`.
//! - Refuses to emit when the gate is closed (mechanism: early return on
//!   `Enabled`).
//!
//! ## Limits
//!
//! - Does not open an OTLP connection or send HTTP itself: delivery is owned by
//!   the `Diagnostics::Emit` / `Console::Telemetry` pipe and still depends on
//!   the `Telemetry` feature, debug assertions, and the build-time
//!   `Capture`/`OTLP` constants.
//! - `RecordSpan` uses the emission time as the OTLP end timestamp; the DTO's
//!   `end_time` is carried as a span attribute.
//! - A later change to `Capture`/`Emit` is not observed: the gate is cached on
//!   the handle.
//! - Does not validate metric names, counts, sums or span identifiers.

/// OTel telemetry service handle.
#[derive(Clone)]
pub struct TelemetryTelemetryService {
	/// Whether the OTLP gate was open when this handle was constructed.
	Enabled:bool,
}

pub mod New;

pub mod Enabled;

pub mod RecordEvent;

pub mod RecordMetric;

pub mod RecordSpan;

pub mod ImplDefault;
