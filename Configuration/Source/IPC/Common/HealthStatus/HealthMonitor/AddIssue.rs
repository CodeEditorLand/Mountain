impl Struct {

	/// Record an issue (duplicates allowed) and recalculate the score.
	pub fn AddIssue(&mut self, Issue:HealthIssue::Enum) {
		let Severity = Issue.Severity();

		self.Issues.push((Issue, Severity));

		self.Recalculate();
	}
}

use super::*;
