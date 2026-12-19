//! # Mountain::IPC::DevLog::NowNano: wall-clock nanoseconds
//!
//! ## What this is
//!
//! Wall-clock nanoseconds since the UNIX epoch, used as the start tick for OTLP
//! spans and per-IPC latency measurements; delegates to the shared
//! `Console::Telemetry::Timestamp`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: returns `0` if the clock is before the epoch.

pub fn Fn() -> u64 { Console::Telemetry::Timestamp() }
