//! # LibraryMountain::RPC::Service::Windows::Struct::Remove: remove a window record

use super::super::Struct;

impl Struct {
	/// Removes a window record, reporting whether it existed.
	pub fn Remove(&self, Label:&str) -> bool {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Guard.remove(Label).is_some()
	}
}
