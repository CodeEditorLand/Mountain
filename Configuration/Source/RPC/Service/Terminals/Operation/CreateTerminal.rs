//! # LibraryMountain::RPC::Service::Terminals::CreateTerminal: create a terminal

impl ServiceTerminalsRow {

	/// Creates a terminal through the attached provider.
	///
	/// # Errors
	///
	/// Returns `Unknown` when no provider is attached, or the provider's error.
	pub async fn CreateTerminal(
		&self,

		OptionsValue:Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		match &self.Provider {
			Some(Provider) => Provider.CreateTerminal(OptionsValue).await,

			None => Err(Self::Missing()),
		}
	}
}

use serde_json::Value;

use Common::{
	Error::Common as Error_Common,
	Services::Surface::Terminal::Provider::TerminalProviderTrait as _,
};

use super::super::ServiceTerminalsRow;
