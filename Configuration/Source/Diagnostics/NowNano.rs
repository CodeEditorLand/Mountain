//! # LibraryMountain::Diagnostics::NowNano: span start timestamp

/// Nanosecond timestamp for a span start; compiled only with the `Telemetry`
/// feature so untracked builds pay no clock read.
#[cfg(feature = "Telemetry")]
pub fn Fn() -> u64 { DevLogNowNano::Fn() }

#[cfg(feature = "Telemetry")]
use crate::IPC::DevLog::NowNano as DevLogNowNano;
