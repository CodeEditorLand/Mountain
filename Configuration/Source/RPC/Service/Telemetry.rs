//! # LibraryMountain::RPC::Service::Telemetry: OTEL telemetry RPC
//!
//! ## Contract
//!
//! - Declares the telemetry children: `ServiceMetrics` (metric snapshot DTO),
//!   `TelemetryService` (service handle) and `TraceSpan` (span DTO).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one telemetry
//!   concern.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Service metrics DTO: captures name, count, and sum for a single metric
/// snapshot.
pub mod ServiceMetrics;

/// Telemetry service: OTEL telemetry service handle gated by the OTLP switch.
pub mod TelemetryService;

/// Trace span DTO: models a single OTEL span with ID, parent, timing, and name.
pub mod TraceSpan;
