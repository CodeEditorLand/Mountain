use super::*;

impl Struct {

	/// Check if connection is currently active
	pub fn IsConnected(&self) -> bool {
		self.state == ConnectionState::Enum::Connected
	}
}
