//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::New: telemetry handle constructor

use super::Struct;

impl Struct {
	/// Creates a new telemetry service handle.
	pub fn new() -> Self {
		Self { Enabled:Common::Telemetry::Allowed::OTLP::Fn() }
	}
}
