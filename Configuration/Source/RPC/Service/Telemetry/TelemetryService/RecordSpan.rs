//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::RecordSpan: record a span

impl TelemetryTelemetryService {

	/// Records one trace span: off-device through `Common::Telemetry::Delivery`
	/// when the handle consent allows it, and locally when the dev gate is open.
	///
	/// With the `Telemetry` feature and a non-negative `start_time` the span
	/// is forwarded to the `Diagnostics::Emit::EmitSpan` OTLP pipe. The DTO
	/// timestamps are Unix-epoch nanoseconds; `end_time` is carried as an
	/// attribute because the emitter stamps the completion time itself.
	pub fn RecordSpan(&self, Span:&TraceSpan::TelemetryTraceSpan) {
		let Parent = Span.parent_span_id.as_deref().unwrap_or("");

		let End = Span.end_time.map(|T| T.to_string()).unwrap_or_default();

		let Attributes = [
			("telemetry.kind", "span"),

			("telemetry.trace_id", Span.trace_id.as_str()),

			("telemetry.span_id", Span.span_id.as_str()),

			("telemetry.parent_span_id", Parent),

			("telemetry.end_time", End.as_str()),
		];

		Common::Telemetry::Delivery::Event(
			Common::Telemetry::Consent::TelemetryKindEnum::Usage,

			Span.name.as_str(),

			&Attributes,

			&self.Consent,
		);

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

		#[cfg(feature = "Telemetry")]
		{
			if Span.start_time >= 0 {
				crate::Diagnostics::Emit::EmitSpan::Fn(
					Span.name.as_str(),

					Span.start_time as u64,

					&Attributes,
				);
			}
		}
	}
}

use crate::dev_log;

use super::{super::TraceSpan, TelemetryTelemetryService};
