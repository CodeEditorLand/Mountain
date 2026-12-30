//! # LibraryMountain::RPC::Service::Terminals::SendTextToTerminal: send text to a terminal

impl Struct {
	/// Sends text to a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn SendTextToTerminal(
		&self,

		TerminalID:u64,

		Text:String,
	) -> Result<(), Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => {
				Provider.SendTextToTerminal(TerminalID, Text).await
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
