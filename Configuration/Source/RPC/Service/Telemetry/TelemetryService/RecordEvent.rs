//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::RecordEvent: record an event

impl Struct {

	/// Records one telemetry event when the gate is open.
	///
	/// With the `Telemetry` feature the event is also forwarded to the
	/// `Diagnostics::Emit::EmitEvent` OTLP pipe; without it only the local
	/// `telemetry` dev-log line is written.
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

		#[cfg(feature = "Telemetry")]
		{
			let Serialized = Properties.to_string();

			crate::Diagnostics::Emit::EmitEvent::Fn(
				Name,

				&[
					("telemetry.kind", "event"),

					("telemetry.name", Name),

					("telemetry.properties", Serialized.as_str()),
				],
			);
		}
	}
}

use serde_json::Value;

use crate::dev_log;

use super::Struct;
