//! # LibraryMountain::RPC::Service::Terminals::ResizeTerminal: resize a terminal

impl ServiceTerminalsRow {
	/// Resizes a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn ResizeTerminal(
		&self,

		TerminalID: u64,

		Columns: u16,

		Rows: u16,
	) -> Result<(), Error_Common::ErrorCommon> {
		match &self.Provider {
			Some(Provider) => {
				Provider.ResizeTerminal(TerminalID, Columns, Rows).await
			},

			None => Err(Self::Missing()),
		}
	}
}

use Common::{
	Error::Common as Error_Common,
	Services::Surface::Terminal::Provider::TerminalProviderTrait as _,
};

use super::super::ServiceTerminalsRow;
