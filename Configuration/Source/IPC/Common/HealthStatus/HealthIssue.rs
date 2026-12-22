//! # LibraryMountain::IPC::Common::HealthStatus::HealthIssue: health issue tags
//!
//! ## Contract
//!
//! - `Enum`: tagged health issue (`HighLatency`, `MemoryPressure`,
//!   `ConnectionLoss`, `QueueOverflow`, `SecurityViolation`,
//!   `PerformanceDegradation`, `Custom`), each variant carrying a description.
//! - `Severity(&self) -> SeverityLevel::Enum`: maps each tag to a fixed level
//!   in one place (`HighLatency`, `MemoryPressure` and `PerformanceDegradation`
//!   are `Medium`; `ConnectionLoss` and `QueueOverflow` are `High`;
//!   `SecurityViolation` is `Critical`; `Custom` is `Low`).
//! - `Description(&self) -> &str`: returns the variant's description.
//!
//! ## Limits
//!
//! - The description is an opaque string and the severity is fixed per variant;
//!   a caller cannot pass a severity with a `Custom` issue.

use serde::{Deserialize, Serialize};

use crate::IPC::Common::HealthStatus::SeverityLevel;

/// A tagged health issue with a human-readable description.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Enum {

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

impl Enum {

	/// Return the fixed severity of this issue tag.
	pub fn Severity(&self) -> SeverityLevel::Enum {
		match self {
			Enum::HighLatency(_) => SeverityLevel::Enum::Medium,

			Enum::MemoryPressure(_) => SeverityLevel::Enum::Medium,

			Enum::ConnectionLoss(_) => SeverityLevel::Enum::High,

			Enum::QueueOverflow(_) => SeverityLevel::Enum::High,

			Enum::SecurityViolation(_) => SeverityLevel::Enum::Critical,

			Enum::PerformanceDegradation(_) => SeverityLevel::Enum::Medium,

			Enum::Custom(_) => SeverityLevel::Enum::Low,
		}
	}

	/// Return the description carried by the variant.
	pub fn Description(&self) -> &str {
		match self {
			Enum::HighLatency(D)

			| Enum::MemoryPressure(D)

			| Enum::ConnectionLoss(D)

			| Enum::QueueOverflow(D)

			| Enum::SecurityViolation(D)

			| Enum::PerformanceDegradation(D)

			| Enum::Custom(D) => D,
		}
	}
}
