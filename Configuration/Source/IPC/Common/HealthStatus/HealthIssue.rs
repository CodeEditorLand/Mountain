//! # LibraryMountain::IPC::Common::HealthStatus::HealthIssue: health issue tags
//!
//! ## Contract
//!
//! - `HealthStatusHealthIssue`: tagged health issue (`HighLatency`,
//!   `MemoryPressure`, `ConnectionLoss`, `QueueOverflow`, `SecurityViolation`,
//!   `PerformanceDegradation`, `Custom`), each variant carrying a description.
//! - `Severity(&self) -> SeverityLevel::HealthStatusSeverityLevelEnumType`:
//!   maps each tag to a fixed level in one place (`HighLatency`,
//!   `MemoryPressure` and `PerformanceDegradation` are `Medium`;
//!   `ConnectionLoss` and `QueueOverflow` are `High`; `SecurityViolation` is
//!   `Critical`; `Custom` is `Low`).
//! - `Description(&self) -> &str`: returns the variant's description.
//!
//! ## Limits
//!
//! - The description is an opaque string and the severity is fixed per variant;
//!   a caller cannot pass a severity with a `Custom` issue.

pub mod Severity;

pub mod Description;

/// A tagged health issue with a human-readable description.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HealthStatusHealthIssue {
	/// High latency, carrying its description.
	HighLatency(String),

	/// Memory pressure, carrying its description.
	MemoryPressure(String),

	/// Connection loss, carrying its description.
	ConnectionLoss(String),

	/// Queue overflow, carrying its description.
	QueueOverflow(String),

	/// Security violation, carrying its description.
	SecurityViolation(String),

	/// Performance degradation, carrying its description.
	PerformanceDegradation(String),

	/// Caller-defined issue, carrying its description.
	Custom(String),
}

use serde::{Deserialize, Serialize};

use crate::IPC::Common::HealthStatus::SeverityLevel;
