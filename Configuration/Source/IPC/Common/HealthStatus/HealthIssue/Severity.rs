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
}

use super::*;
