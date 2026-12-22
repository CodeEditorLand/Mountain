//! # LibraryMountain::IPC::Common::PerformanceMetrics::ThroughputMetrics
//!
//! ## Contract
//!
//! - `Struct`: per-direction message and byte counters pinned to `StartTime`.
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

use std::time::Instant;

/// Per-direction message and byte counters with a fixed start time.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Messages counted as received.
	pub MessagesReceived:u64,

	/// Messages counted as sent.
	pub MessagesSent:u64,

	/// Bytes counted as received.
	pub BytesReceived:u64,

	/// Bytes counted as sent.
	pub BytesSent:u64,

	/// Instant the counters started.
	pub StartTime:Instant,
}

impl Struct {

	/// Create zeroed counters with `StartTime` set to now.
	pub fn new() -> Self {
		Self {
			BytesReceived:0,

			BytesSent:0,

			MessagesReceived:0,

			MessagesSent:0,

			StartTime:Instant::now(),
		}
	}

	/// Count one received message of `Bytes` bytes.
	pub fn RecordReceived(&mut self, Bytes:u64) {
		self.MessagesReceived += 1;

		self.BytesReceived += Bytes;
	}

	/// Count one sent message of `Bytes` bytes.
	pub fn RecordSent(&mut self, Bytes:u64) {
		self.MessagesSent += 1;

		self.BytesSent += Bytes;
	}

	/// Received messages per second since `StartTime`, or `0.0` when no time
	/// has elapsed.
	pub fn MessagesPerSecondReceived(&self) -> f64 {
		let Elapsed = self.StartTime.elapsed().as_secs_f64();

		if Elapsed > 0.0 { self.MessagesReceived as f64 / Elapsed } else { 0.0 }
	}

	/// Sent messages per second since `StartTime`, or `0.0` when no time has
	/// elapsed.
	pub fn MessagesPerSecondSent(&self) -> f64 {
		let Elapsed = self.StartTime.elapsed().as_secs_f64();

		if Elapsed > 0.0 { self.MessagesSent as f64 / Elapsed } else { 0.0 }
	}

	/// Received bytes per second since `StartTime`, or `0.0` when no time has
	/// elapsed.
	pub fn BytesPerSecondReceived(&self) -> f64 {
		let Elapsed = self.StartTime.elapsed().as_secs_f64();

		if Elapsed > 0.0 { self.BytesReceived as f64 / Elapsed } else { 0.0 }
	}

	/// Sent bytes per second since `StartTime`, or `0.0` when no time has
	/// elapsed.
	pub fn BytesPerSecondSent(&self) -> f64 {
		let Elapsed = self.StartTime.elapsed().as_secs_f64();

		if Elapsed > 0.0 { self.BytesSent as f64 / Elapsed } else { 0.0 }
	}
}

impl Default for Struct {

	fn default() -> Self { Self::new() }
}
