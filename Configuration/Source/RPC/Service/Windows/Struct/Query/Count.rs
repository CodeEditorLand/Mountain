//! # LibraryMountain::RPC::Service::Windows::Struct::Count: registered window count

impl Struct {
	/// Returns the number of registered windows.
	pub fn Count(&self) -> usize {
		let Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Guard.len()
	}
}

use super::super::Struct;
