//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::Telemetry: telemetry and diagnostics channel index
//!
//! ## Contract
//!
//! - `MUST` declare the telemetry appender channels (`Telemetry`), the test
//!   result channel (`TestResults`), the browser view group channel
//!   (`BrowserViewGroup`), the V8 inspector profiling channel
//!   (`V8InspectProfiling`) and the diagnostics channel (`Diagnostics`).
//! - `Telemetry` owns the consent-gated delivery of `telemetryAppender` and
//!   `customEndpointTelemetry` events through `Common::Telemetry::Delivery`;
//!   `TestResults`, `BrowserViewGroup`, `V8InspectProfiling` and `Diagnostics`
//!   keep their local handlers.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Browser view group channel (`browserViewGroup`).
pub mod BrowserViewGroup;

/// Diagnostics channel (`diagnostics`).
pub mod Diagnostics;

/// Telemetry appender channels (`telemetryAppender`,
/// `customEndpointTelemetry`).
pub mod Telemetry;

/// Test result channel (`test`).
pub mod TestResults;

/// V8 inspector profiling channel (`v8InspectProfiling`).
pub mod V8InspectProfiling;
