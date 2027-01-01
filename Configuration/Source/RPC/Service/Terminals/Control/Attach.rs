//! # LibraryMountain::RPC::Service::Terminals::Attach: bind the terminal provider

impl ServiceTerminalsRow {

	/// Binds the real terminal provider.
	pub fn Attach(
		&mut self,

		Provider:Arc<dyn Common::Services::Surface::Terminal::Provider::TerminalProviderTrait>,
	) {
		self.Provider = Some(Provider);
	}
}

use std::sync::Arc;

use super::super::ServiceTerminalsRow;
