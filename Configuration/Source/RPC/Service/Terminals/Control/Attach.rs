//! # LibraryMountain::RPC::Service::Terminals::Attach: bind the terminal provider

impl Struct {
	/// Binds the real terminal provider.
	pub fn Attach(
		&mut self,

		Provider:Arc<dyn Common::Services::Surface::Terminal::Provider::Trait>,
	) {
		self.Provider = Some(Provider);
	}
}

use std::sync::Arc;

use super::super::Struct;
