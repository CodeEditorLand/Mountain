//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::Telemetry: telemetry level projection leaves
//!
//! Router for the telemetry level projection and notification leaves; each
//! child owns one item.

/// TelemetryLevelOf.
#[path = "TelemetryLevelOf.rs"]
pub mod TelemetryLevelOf;

/// TelemetryInitPayload.
#[path = "TelemetryInitPayload.rs"]
pub mod TelemetryInitPayload;

/// TelemetryLevelPayload.
#[path = "TelemetryLevelPayload.rs"]
pub mod TelemetryLevelPayload;

/// SendTelemetryLevelChanged.
#[path = "SendTelemetryLevelChanged.rs"]
pub mod SendTelemetryLevelChanged;
