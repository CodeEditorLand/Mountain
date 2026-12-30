//! # LibraryMountain::RPC::Service::Terminals::ShowTerminal: show a terminal

impl Struct {
	/// Shows a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn ShowTerminal(
		&self,

		TerminalID:u64,

		PreserveFocus:bool,
	) -> Result<(), Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => {
				Provider.ShowTerminal(TerminalID, PreserveFocus).await
			},

			None => Err(Self::Missing()),
		}
	}
}

use Common::{
	Error::Common as Error_Common,
	Services::Surface::Terminal::Provider::Trait as _,
};

use super::super::Struct;
