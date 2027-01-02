//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::SendTextToTerminal: sends `Text` to the terminal's input channel

/// Sends `Text` to the terminal's input channel.
///
/// # Errors
///
/// Returns `IPCError` when the terminal is unknown or has no input channel,
/// or when the channel send fails.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	TerminalID: u64,

	Text: String,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"terminal",
		"[TerminalProvider] Sending text to terminal ID: {}",
		TerminalID
	);

	if IsExtensionTerminal(TerminalID) {
		SendCocoonNotification(
			&{
				let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
					Environment.Require();

				Eliminated
			},
			"$acceptProcessInput",
			json!([TerminalID, Text]),
		)
		.await;

		return Ok(());
	}

	match Environment
		.ApplicationState
		.Feature
		.Terminals
		.ReadTerminal(TerminalID, |Terminal| {
			Terminal.PTYInputTransmitter.clone()
		})
		.flatten()
	{
		Some(Sender) => {
			Sender.send(Text).await.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: Error.to_string(),
				}
			})
		},

		None => {
			Err(Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Terminal with ID {} not found or has no input \
					 channel.",
					TerminalID
				),
			})
		},
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
};
use serde_json::json;

use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::Environment::Runtime::TerminalProvider::Extensions::IsExtensionTerminal::Fn as IsExtensionTerminal;
use crate::Environment::Runtime::TerminalProvider::Profiles::Default::SendCocoonNotification::Fn as SendCocoonNotification;
use crate::dev_log;
