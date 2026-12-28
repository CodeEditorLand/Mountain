//! # LibraryMountain::RPC::Service::Windows::Struct::Remove: remove a window record

impl Struct {

	/// Removes a window record, reporting whether it existed.
	pub fn Remove(&self, Label:&str) -> bool {
		let mut Guard =
			self.Windows.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

		Guard.remove(Label).is_some()
	}
}

use super::super::Struct;
