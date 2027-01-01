//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::RecordEvent: record an event

impl TelemetryTelemetryService {

	/// Records one telemetry event: off-device through `Common::Telemetry::Delivery`
	/// when the handle consent allows it, and locally when the dev gate is open.
	///
	/// With the `Telemetry` feature the event is also forwarded to the
	/// `Diagnostics::Emit::EmitEvent` OTLP pipe when the dev gate is open; without
	/// it only the local `telemetry` dev-log line is written.
	pub fn RecordEvent(&self, Name:&str, Properties:&Value) {
		let Owned = Common::Telemetry::Delivery::Properties(Properties);

		let Attributes:Vec<(&str, &str)> = Owned
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
			.collect();

		Common::Telemetry::Delivery::Event(
			Common::Telemetry::Consent::TelemetryKindEnum::Usage,

			Name,

			&Attributes,

			&self.Consent,
		);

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
			crate::Diagnostics::Emit::EmitEvent::Fn(
				Name,

				&[
					("telemetry.kind", "event"),

					("telemetry.name", Name),

					("telemetry.properties", Properties.to_string().as_str()),
				],
			);
		}
	}
}

use serde_json::Value;

use crate::dev_log;

use super::TelemetryTelemetryService;
