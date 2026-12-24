//! # LibraryMountain::RPC::Service::Windows::Struct::Count: registered window count

use super::super::Struct;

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
