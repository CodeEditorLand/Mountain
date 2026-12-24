//! # LibraryMountain::RPC::Service::Windows::Struct::Focused: first focused window

use super::super::super::WindowRecord;
use super::super::Struct;

impl Struct {
	/// Returns the first focused window, if any.
	pub fn Focused(&self) -> Option<WindowRecord::Struct> {
		let Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		Guard.values().find(|Window| Window.Focused).cloned()
	}
}
