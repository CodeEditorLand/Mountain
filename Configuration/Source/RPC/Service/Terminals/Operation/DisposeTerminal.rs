//! # LibraryMountain::RPC::Service::Terminals::DisposeTerminal: dispose a terminal

impl ServiceTerminalsRow {

	/// Disposes a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn DisposeTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Error_Common::ErrorCommon> {
		match &self.Provider {
			Some(Provider) => Provider.DisposeTerminal(TerminalID).await,

			None => Err(Self::Missing()),
		}
	}
}

use Common::{
	Error::Common as Error_Common,
	Services::Surface::Terminal::Provider::TerminalProviderTrait as _,
};

use super::super::ServiceTerminalsRow;
