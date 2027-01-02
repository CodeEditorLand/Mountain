//! # LibraryMountain::IPC::Common::PerformanceMetrics::ThroughputMetrics: per-direction message and byte counters with a fixed start time
//!
//! ## Contract
//!
//! - `PerformanceMetricsThroughputMetrics`: per-direction message and byte
//!   counters pinned to `StartTime`. `StartTime` is a monotonic uptime reading
//!   from the injected `Hosted::Time::Clock::Clock`; `With_Clock` selects the clock.
//! - `RecordReceived(<Bytes>)` / `RecordSent(<Bytes>)`: increment the matching
//!   message count and add `Bytes` to the matching byte total.
//! - `MessagesPerSecondReceived`, `MessagesPerSecondSent`,
//!   `BytesPerSecondReceived`, `BytesPerSecondSent`: divide the matching total
//!   by seconds elapsed since `StartTime`; return `0.0` when elapsed is zero.
//!
//! ## Limits
//!
//! - `StartTime` is fixed at construction; rates average over the whole
//!   lifetime, not a sliding window.

pub mod New;

pub mod RecordReceived;

pub mod RecordSent;

pub mod MessagesPerSecondReceived;

pub mod MessagesPerSecondSent;

pub mod BytesPerSecondReceived;

pub mod BytesPerSecondSent;

pub mod ImplDefault;

#[cfg(test)]
mod Test;

/// Per-direction message and byte counters with a fixed start time.
#[derive(Clone)]
pub struct PerformanceMetricsThroughputMetrics {
	/// Messages counted as received.
	pub MessagesReceived: u64,

	/// Messages counted as sent.
	pub MessagesSent: u64,

	/// Bytes counted as received.
	pub BytesReceived: u64,

	/// Bytes counted as sent.
	pub BytesSent: u64,

	/// Monotonic uptime when the counters started.
	pub StartTime: Duration,

	/// Injected monotonic clock for rate elapsed time.
	Clock: Arc<dyn Hosted::Time::Clock::Clock>,
}

impl std::fmt::Debug for PerformanceMetricsThroughputMetrics {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("MessagesReceived", &self.MessagesReceived)
			.field("MessagesSent", &self.MessagesSent)
			.field("BytesReceived", &self.BytesReceived)
			.field("BytesSent", &self.BytesSent)
			.field("StartTime", &self.StartTime)
			.finish()
	}
}

use std::{sync::Arc, time::Duration};
