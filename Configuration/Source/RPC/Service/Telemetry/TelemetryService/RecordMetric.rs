//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::RecordMetric: record a metric

impl TelemetryTelemetryService {
	/// Records one metric snapshot when the gate is open.
	///
	/// With the `Telemetry` feature the snapshot is also forwarded to the
	/// `Diagnostics::Emit::EmitMetric` OTLP pipe; without it only the local
	/// `telemetry` dev-log line is written.
	pub fn RecordMetric(&self, Metric:&ServiceMetrics::TelemetryServiceMetricsRow) {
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

		#[cfg(feature = "Telemetry")]
		{
			let Count = Metric.count.to_string();

			let Sum = Metric.sum.to_string();

			crate::Diagnostics::Emit::EmitMetric::Fn(
				Metric.name.as_str(),
				Metric.count,
				Metric.sum,
				&[
					("telemetry.kind", "metric"),
					("telemetry.name", Metric.name.as_str()),
					("telemetry.count", Count.as_str()),
					("telemetry.sum", Sum.as_str()),
				],
			);
		}
	}
}

use crate::dev_log;
use super::{super::ServiceMetrics, TelemetryTelemetryService};
