//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::RecordSpan: record a span

use crate::dev_log;

use super::super::TraceSpan;
use super::Struct;

impl Struct {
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
