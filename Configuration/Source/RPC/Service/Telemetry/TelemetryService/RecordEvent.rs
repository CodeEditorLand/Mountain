//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::RecordEvent: record an event

impl Struct {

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
}

use serde_json::Value;

use crate::dev_log;

use super::Struct;
