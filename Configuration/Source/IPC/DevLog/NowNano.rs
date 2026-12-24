//! # LibraryMountain::IPC::DevLog::NowNano: wall-clock nanoseconds
//!
//! ## Contract
//!
//! - `Fn() -> u64`: returns the shared `Console::Telemetry::Timestamp()` value,
//!   the wall-clock nanoseconds used as a start tick for OTLP spans and per-IPC
//!   latency.
//!
//! ## Limits
//!
//! - Resolution, epoch handling and monotonicity are owned by
//!   `Console::Telemetry::Timestamp`; this wrapper adds no guarantees.

/// Current wall-clock nanoseconds from the shared telemetry timestamp.
pub fn Fn() -> u64 { Console::Telemetry::Emit::Timestamp::Fn() }
