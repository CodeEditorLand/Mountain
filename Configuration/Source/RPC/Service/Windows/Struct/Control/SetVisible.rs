//! # LibraryMountain::RPC::Service::Windows::Struct::SetVisible: set window visibility

impl Struct {

	/// Sets a window's visibility, reporting whether the label existed.
	pub fn SetVisible(&self, Label:&str, Visible:bool) -> bool {
		let mut Guard = self
			.Windows
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		match Guard.get_mut(Label) {
			Some(Window) => {
				Window.Visible = Visible;

				true
			},

			None => false,
		}
	}
}

use super::super::Struct;
