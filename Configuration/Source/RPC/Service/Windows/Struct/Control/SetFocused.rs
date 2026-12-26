//! # LibraryMountain::RPC::Service::Windows::Struct::SetFocused: set window focus flag

impl Struct {

	/// Sets a window's focus flag, reporting whether the label existed.
	pub fn SetFocused(&self, Label:&str, Focused:bool) -> bool {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		match Guard.get_mut(Label) {
			Some(Window) => {
				Window.Focused = Focused;

				true
			},

			None => false,
		}
	}
}

use super::super::Struct;
