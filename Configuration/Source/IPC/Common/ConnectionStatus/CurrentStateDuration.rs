use super::*;

impl Struct {

	/// Get the duration the connection has been in its current state
	pub fn CurrentStateDuration(&self) -> Duration {
		self.state_since.elapsed()
	}
}
