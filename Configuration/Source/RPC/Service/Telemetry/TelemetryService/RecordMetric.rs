//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::RecordMetric: record a metric

impl Struct {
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
}

use crate::dev_log;

use super::super::ServiceMetrics;
use super::Struct;
