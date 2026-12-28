impl Struct {

	/// Check whether the state is `Connected` or `Connecting`.
	pub fn IsHealthy(&self) -> bool {
		matches!(
			self.state,

			ConnectionState::Enum::Connected
				| ConnectionState::Enum::Connecting
		)
	}
}

use super::*;
