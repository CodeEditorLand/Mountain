//! # LibraryMountain::RPC::Telemetry::TelemetryService: OTEL service placeholder
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: constructs the telemetry service handle.
//! - `Default::default() -> Self`: delegates to `Struct::new`.
//! - `MUST NOT` hold state: the handle is a zero-sized placeholder.
//!
//! ## Limits
//!
//! - Does not wire OTEL: no exporter, tracer, meter or configuration is held.
/// OTEL telemetry service handle.
pub struct Struct;

impl Struct {
	/// Creates a new telemetry service handle.
	pub fn new() -> Self { Self {} }
}

impl Default for Struct {
	/// Creates a new telemetry service handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}
