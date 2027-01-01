//! # LibraryMountain::IPC::Common::PerformanceMetrics: performance observation
//!
//! ## Contract
//!
//! - Declares two observation primitives:
//!   `PerformanceMetrics::PerformanceMetricsPerformanceMetrics` (point-in-time
//!   snapshot of throughput, latency, success rate, compression, pool and host
//!   resources) and `ThroughputMetrics::PerformanceMetricsThroughputMetrics`
//!   (directional counters pinned to a `StartTime` for rate calculations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the structs.
//! - No consumer outside `IPC::Common` today; `IPC::StatusReporter` reports its
//!   own metrics shape.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod PerformanceMetrics;

pub mod ThroughputMetrics;
