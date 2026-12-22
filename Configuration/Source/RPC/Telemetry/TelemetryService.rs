//! # LibraryMountain::RPC::Telemetry::TelemetryService: OTEL telemetry service
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: constructs the telemetry service handle and
//!   captures the OTLP gate from `Common::Telemetry::Allowed::OTLP::Fn()`.
//! - `Default::default() -> Self`: delegates to `Struct::new`.
//! - `Enabled() -> bool`: reports whether the captured OTLP gate is open.
//! - `RecordEvent(&str, &Value)`, `RecordMetric(&ServiceMetrics::Struct)` and
//!   `RecordSpan(&TraceSpan::Struct)`: when enabled, log the payload through
//!   the `telemetry` dev-log tag; when disabled they are a silent no-op.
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

use serde_json::Value;

use crate::dev_log;

use super::{ServiceMetrics, TraceSpan};

/// OTEL telemetry service handle.
#[derive(Clone)]
pub struct Struct {

	/// Whether the OTLP gate was open when this handle was constructed.
	Enabled:bool,
}

impl Struct {

	/// Creates a new telemetry service handle.
	pub fn new() -> Self {
		Self { Enabled:Common::Telemetry::Allowed::OTLP::Fn() }
	}

	/// Returns whether telemetry recording is enabled for this handle.
	pub fn Enabled(&self) -> bool { self.Enabled }

	/// Records one telemetry event when the gate is open.
	pub fn RecordEvent(&self, Name:&str, Properties:&Value) {
		if !self.Enabled {
			return;
		}

		dev_log!(
			"telemetry",

			"[TelemetryService] event={} properties={}",

			Name,

			Properties
		);
	}

	/// Records one metric snapshot when the gate is open.
	pub fn RecordMetric(&self, Metric:&ServiceMetrics::Struct) {
		if !self.Enabled {
			return;
		}

		dev_log!(
			"telemetry",

			"[TelemetryService] metric={} count={} sum={}",

			Metric.name,

			Metric.count,

			Metric.sum
		);
	}

	/// Records one trace span when the gate is open.
	pub fn RecordSpan(&self, Span:&TraceSpan::Struct) {
		if !self.Enabled {
			return;
		}

		dev_log!(
			"telemetry",

			"[TelemetryService] span={} trace={} spanId={} parent={:?} \
			 start={} end={:?}",
			Span.name,

			Span.trace_id,

			Span.span_id,

			Span.parent_span_id,

			Span.start_time,

			Span.end_time
		);
	}
}

impl Default for Struct {

	/// Creates a new telemetry service handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}
