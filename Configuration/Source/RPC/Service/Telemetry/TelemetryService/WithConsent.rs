//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::WithConsent: consent-carrying telemetry handle

impl TelemetryTelemetryService {
	/// Creates a telemetry service handle carrying a runtime consent decision
	/// for off-device delivery.
	pub fn WithConsent(
		Consent: Common::Telemetry::Consent::TelemetryConsentRow,
	) -> Self {
		Self { Enabled: Common::Telemetry::Allowed::OTLP::Fn(), Consent }
	}
}

use super::TelemetryTelemetryService;
