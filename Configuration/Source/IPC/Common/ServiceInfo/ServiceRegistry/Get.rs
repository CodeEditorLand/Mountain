impl Struct {

	/// Borrow a service by name.
	pub fn Get(&self, Name:&str) -> Option<&ServiceInfo::Struct> {
		self.Services.get(Name)
	}
}

use super::*;
