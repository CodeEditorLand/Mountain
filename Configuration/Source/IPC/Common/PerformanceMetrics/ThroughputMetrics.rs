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


pub mod New;

pub mod RecordReceived;

pub mod RecordSent;

pub mod MessagesPerSecondReceived;

pub mod MessagesPerSecondSent;

pub mod BytesPerSecondReceived;

pub mod BytesPerSecondSent;

pub mod ImplDefault;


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

use std::time::Instant;
