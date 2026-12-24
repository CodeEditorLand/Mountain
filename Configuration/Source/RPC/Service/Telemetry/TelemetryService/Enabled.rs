//! # LibraryMountain::RPC::Service::Telemetry::TelemetryService::Enabled: gate check

use super::Struct;

impl Struct {
	/// Returns whether telemetry recording is enabled for this handle.
	pub fn Enabled(&self) -> bool { self.Enabled }
}
