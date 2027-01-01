//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration::Telemetry: telemetry level projection leaves
//!
//! Router for the telemetry level projection and notification leaves; each
//! child owns one item.
//!
//! The projected level feeds the ext-host telemetry payloads and the IPC
//! telemetry handler's consent decision (`TelemetryLevelOf::Fn`): `off`/absent
//! and legacy `enableTelemetry: false` read as level 0, so no event leaves the
//! device; `crash`, `error` and `all`/`usage` allow the matching kinds.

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
