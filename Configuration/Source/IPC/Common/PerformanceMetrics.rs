//! # Mountain::IPC::Common::PerformanceMetrics: performance observation
//!
//! ## What this is
//!
//! Two complementary observation primitives: `PerformanceMetrics::Struct`
//! (point-in-time snapshot of throughput, latency, success rate, compression,
//! pool and host resources) and `ThroughputMetrics::Struct` (directional
//! counters pinned to a `StartTime` for rate calculations). Zero callers as of
//! 2026-05-02; `IPC::StatusReporter` defines its own shape and the two should
//! converge.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   structs.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod PerformanceMetrics;

pub mod ThroughputMetrics;
