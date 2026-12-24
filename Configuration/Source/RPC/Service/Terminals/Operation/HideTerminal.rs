//! # LibraryMountain::RPC::Service::Terminals::HideTerminal: hide a terminal

use Common::{Error::Common as Error_Common, Terminal::Provider::Trait as _};

use super::super::Struct;

impl Struct {
	/// Hides a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn HideTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Error_Common::Enum> {
		match &self.Provider {
			Some(Provider) => Provider.HideTerminal(TerminalID).await,

			None => Err(Self::Missing()),
		}
	}
}
