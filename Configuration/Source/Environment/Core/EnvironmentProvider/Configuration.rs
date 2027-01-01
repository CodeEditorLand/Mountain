//! # LibraryMountain::Environment::Core::EnvironmentProvider::Configuration: configuration leaves
//!
//! ## Contract
//!
//! - `MUST` keep the lookup leaves (`ConfigurationLookup`,
//!   `ConfigurationLookupSync`, `ConfigurationText`, `ConfigurationTextArray`)
//!   under the `Lookup` category and the telemetry leaves (`TelemetryLevelOf`,
//!   `TelemetryInitPayload`, `TelemetryLevelPayload`,
//!   `SendTelemetryLevelChanged`) under the `Telemetry` category.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one item.
//!
//! ## Categories
//!
//! - `Lookup` groups the configuration lookup and text projection leaves:
//!   `ConfigurationLookup`, `ConfigurationLookupSync`, `ConfigurationText` and
//!   `ConfigurationTextArray`; the dotted-key lookup itself is
//!   `ConfigurationProvider::Runtime::Lookup`.
//! - `Telemetry` groups the telemetry level projection and notification leaves:
//!   `TelemetryLevelOf`, `TelemetryInitPayload`, `TelemetryLevelPayload` and
//!   `SendTelemetryLevelChanged`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Configuration::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "Configuration/Lookup.rs"]
pub mod Lookup;

#[path = "Configuration/Telemetry.rs"]
pub mod Telemetry;

pub use Lookup::*;

pub use Telemetry::*;
