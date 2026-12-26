//! # LibraryMountain::RPC::Service::Windows::Struct::Count: registered window count

impl Struct {

	/// Returns the number of registered windows.
	pub fn Count(&self) -> usize {
		self.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner())
			.len()
	}
}

use super::super::Struct;
