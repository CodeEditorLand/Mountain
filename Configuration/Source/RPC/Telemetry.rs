//! # Mountain::RPC::Telemetry: OTEL telemetry RPC
//!
//! ## What this is
//!
//! OTEL telemetry RPC: `TelemetryService::Struct` is the impl handle, with
//! `TraceSpan::Struct` and `ServiceMetrics::Struct` as the wire DTOs.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   submission.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Service metrics DTO: captures name, count, and sum for a single metric
/// snapshot.
pub mod ServiceMetrics;

/// Telemetry service: routes OTEL trace and metric submission from the
/// extension host.
pub mod TelemetryService;

/// Trace span DTO: models a single OTEL span with ID, parent, timing, and name.
pub mod TraceSpan;
