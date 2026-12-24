impl Struct {

	/// Mutably borrow a service by name without stamping `LastDiscovery`.
	pub fn GetMut(&mut self, Name:&str) -> Option<&mut ServiceInfo::Struct> {
		self.Services.get_mut(Name)
	}
}

use super::*;
