//! # LibraryMountain::RPC::Service::Windows::Struct::List: list registered windows

impl Struct {

	/// Returns every registered window in label order.
	pub fn List(&self) -> Vec<WindowRecord::Struct> {
		self.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner())
			.values()
			.cloned()
			.collect()
	}
}

use super::super::{super::WindowRecord, Struct};
