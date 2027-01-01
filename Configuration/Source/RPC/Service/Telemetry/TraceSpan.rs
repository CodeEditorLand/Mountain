//! # LibraryMountain::RPC::Service::Telemetry::TraceSpan: OTel span DTO
//!
//! ## Contract
//!
//! - `TelemetryTraceSpan`: serializable trace-span DTO carrying `trace_id`,
//!   `span_id`, optional `parent_span_id`, `name`, `start_time` and optional
//!   `end_time`. Timestamps are Unix-epoch nanoseconds, matching OTLP.
//! - `MUST` round-trip through `serde` unchanged: every field is serialized.
//!
//! ## Limits
//!
//! - Does not validate identifier formats.
//! - Does not compute duration or enforce `end_time >= start_time`.

/// OTel trace span: models a single span with trace ID, span ID, parent, name,
/// and timing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryTraceSpan {
	/// Trace identifier of the span.
	pub trace_id: String,

	/// Span identifier.
	pub span_id: String,

	/// Parent span identifier, absent for a root span.
	pub parent_span_id: Option<String>,

	/// Span name.
	pub name: String,

	/// Span start timestamp in Unix-epoch nanoseconds.
	pub start_time: i64,

	/// Span end timestamp in Unix-epoch nanoseconds, absent while the span is
	/// open.
	pub end_time: Option<i64>,
}

use serde::{Deserialize, Serialize};
