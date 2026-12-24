use super::*;

impl Struct {

	/// Return the recorded issues whose severity equals `Severity`, in
	/// insertion order.
	pub fn IssuesBySeverity(
		&self,

		Severity:SeverityLevel::Enum,
	) -> Vec<&HealthIssue::Enum> {
		self.Issues
			.iter()
			.filter(|(_, S)| *S == Severity)
			.map(|(I, _)| I)
			.collect()
	}
}
