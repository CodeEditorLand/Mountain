use super::*;

impl Struct {

	/// Increment `RecoveryAttempts` by one.
	pub fn IncrementRecoveryAttempts(&mut self) { self.RecoveryAttempts += 1; }
}
