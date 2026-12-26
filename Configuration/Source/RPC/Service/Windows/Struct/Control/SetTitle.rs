//! # LibraryMountain::RPC::Service::Windows::Struct::SetTitle: set a window title

impl Struct {

	/// Sets a window's title, reporting whether the label existed.
	pub fn SetTitle(&self, Label:&str, Title:String) -> bool {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		match Guard.get_mut(Label) {
			Some(Window) => {
				Window.Title = Title;

				true
			},

			None => false,
		}
	}
}

use super::super::Struct;
