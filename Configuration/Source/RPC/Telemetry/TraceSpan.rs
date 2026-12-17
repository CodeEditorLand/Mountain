//! # Mountain::RPC::Telemetry::TraceSpan: OTEL span DTO
//!
//! ## What this is
//!
//! OTEL trace-span DTO modelling a single span: `trace_id`, `span_id`,
//! optional `parent_span_id`, `name`, `start_time` and optional `end_time`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.
use serde::{Deserialize, Serialize};

/// OTEL trace span: models a single span with trace ID, span ID, parent, name,
/// and timing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub trace_id:String,

	pub span_id:String,

	pub parent_span_id:Option<String>,

	pub name:String,

	pub start_time:i64,

	pub end_time:Option<i64>,
}
