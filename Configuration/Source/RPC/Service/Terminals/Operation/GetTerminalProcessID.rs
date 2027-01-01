//! # LibraryMountain::RPC::Service::Terminals::GetTerminalProcessID: read a terminal process id

impl ServiceTerminalsRow {
	/// Reads a terminal's process id through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn GetTerminalProcessID(
		&self,

		TerminalID: u64,
	) -> Result<Option<u32>, Error_Common::ErrorCommon> {
		match &self.Provider {
			Some(Provider) => Provider.GetTerminalProcessID(TerminalID).await,

			None => Err(Self::Missing()),
		}
	}
}

use Common::{
	Error::Common as Error_Common,
	Services::Surface::Terminal::Provider::TerminalProviderTrait as _,
};

use super::super::ServiceTerminalsRow;
