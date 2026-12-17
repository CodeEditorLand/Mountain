//! # Mountain::IPC::Common::HealthStatus::HealthIssue
//!
//! ## What this is
//!
//! Tagged health issue enum (`HighLatency`, `MemoryPressure`, `ConnectionLoss`,
//! `QueueOverflow`, `SecurityViolation`, `PerformanceDegradation`, `Custom`),
//! each carrying a description; `Severity` maps tags to `SeverityLevel` in one
//! place so `HealthMonitor` stays a pure aggregation.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable enum.

use serde::{Deserialize, Serialize};

use crate::IPC::Common::HealthStatus::SeverityLevel;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Enum {
	HighLatency(String),

	MemoryPressure(String),

	ConnectionLoss(String),

	QueueOverflow(String),

	SecurityViolation(String),

	PerformanceDegradation(String),

	Custom(String),
}

impl Enum {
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
