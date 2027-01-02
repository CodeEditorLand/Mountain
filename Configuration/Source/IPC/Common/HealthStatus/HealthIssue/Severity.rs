//! # LibraryMountain::IPC::Common::HealthStatus::HealthIssue::Severity: return the fixed severity of this issue tag

impl HealthStatusHealthIssue {
	/// Return the fixed severity of this issue tag.
	pub fn Severity(&self) -> SeverityLevel::HealthStatusSeverityLevelEnumType {
		match self {
			HealthStatusHealthIssue::HighLatency(_) => {
				SeverityLevel::HealthStatusSeverityLevelEnumType::Medium
			},

			HealthStatusHealthIssue::MemoryPressure(_) => {
				SeverityLevel::HealthStatusSeverityLevelEnumType::Medium
			},

			HealthStatusHealthIssue::ConnectionLoss(_) => {
				SeverityLevel::HealthStatusSeverityLevelEnumType::High
			},

			HealthStatusHealthIssue::QueueOverflow(_) => {
				SeverityLevel::HealthStatusSeverityLevelEnumType::High
			},

			HealthStatusHealthIssue::SecurityViolation(_) => {
				SeverityLevel::HealthStatusSeverityLevelEnumType::Critical
			},

			HealthStatusHealthIssue::PerformanceDegradation(_) => {
				SeverityLevel::HealthStatusSeverityLevelEnumType::Medium
			},

			HealthStatusHealthIssue::Custom(_) => {
				SeverityLevel::HealthStatusSeverityLevelEnumType::Low
			},
		}
	}
}

use super::*;
