//! # LibraryMountain::IPC::StatusReporter::Health::HealthIssueType: issue type enum
//!
//! ## Contract
//!
//! - Declares the anomaly discriminator for
//!   `HealthIssue::HealthHealthIssueRow`: `HighLatency`, `MemoryPressure`,
//!   `ConnectionLoss`, `QueueOverflow`, `SecurityViolation` and
//!   `PerformanceDegradation`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only enum; severity and scoring live in
//!   `Reporter::Check::Health`.

/// Kind of anomaly detected during a health check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthHealthIssueType {
	/// Average processing latency exceeded the check threshold.
	HighLatency,

	/// Memory pressure was detected.
	MemoryPressure,

	/// The IPC server reported no active connection.
	ConnectionLoss,

	/// The IPC message queue exceeded 100 messages.
	QueueOverflow,

	/// A security violation was detected.
	SecurityViolation,

	/// Performance degradation was detected.
	PerformanceDegradation,
}

use serde::{Deserialize, Serialize};
