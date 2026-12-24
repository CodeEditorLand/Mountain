use super::*;

impl Struct {

	/// Remove every equal issue and recalculate; absent issues are a no-op.
	pub fn RemoveIssue(&mut self, Issue:&HealthIssue::Enum) {
		self.Issues.retain(|(I, _)| I != Issue);

		self.Recalculate();
	}
}
