//! # LibraryMountain::Diagnostics::NowNano: span start timestamp

#[cfg(feature = "Telemetry")]
use crate::IPC::DevLog::NowNano as DevLogNowNano;

/// Nanosecond timestamp for a span start; compiled only with the `Telemetry`
/// feature so untracked builds pay no clock read.
#[cfg(feature = "Telemetry")]
pub fn Fn() -> u64 { DevLogNowNano::Fn() }
