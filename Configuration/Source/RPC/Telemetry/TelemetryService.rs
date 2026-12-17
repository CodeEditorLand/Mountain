//! # Mountain::RPC::Telemetry::TelemetryService: OTEL placeholder
//!
//! ## What this is
//!
//! OTEL telemetry service handle; currently a placeholder `Struct` with
//! `new`/`Default`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: no OTEL wiring yet.
/// OTEL telemetry service handle.
pub struct Struct;

/// Creates a new `Struct`.
impl Struct {
	pub fn new() -> Self { Self {} }
}

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
