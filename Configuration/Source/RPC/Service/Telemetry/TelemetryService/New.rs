//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::New: telemetry handle constructor

impl TelemetryTelemetryService {
	/// Creates a new telemetry service handle with consent `Off`.
	pub fn new() -> Self {
		Self {
			Enabled: Common::Telemetry::Allowed::OTLP::Fn(),

			Consent: Common::Telemetry::Consent::TelemetryConsentRow::Off(),
		}
	}
}

use super::TelemetryTelemetryService;
