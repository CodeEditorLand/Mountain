//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Operations::CloseChannel_With: marks the named channel hidden, then emits `OutputReveal`

/// Marks the named channel hidden, then emits `OutputReveal`.
#[cfg(not(feature = "ReactorOutput"))]
pub(crate) fn Fn<F>(
	Channels: &ChannelsState,

	ChannelIdentifier: &str,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match {
		let Eliminated: Option<Value> =
			Channels.update(ChannelIdentifier, |_, ChannelState| {
				ChannelState.IsVisible = false;

				// Re-use OutputReveal with `preserveFocus: true` and
				// `visible: false` to push the updated visibility state -
				// SkyEvent has no dedicated Hide variant; the renderer's
				// reveal handler is idempotent and reads the latest IsVisible
				// from state.
				json!({
					"channel": ChannelIdentifier,
					"preserveFocus": true,
					"visible": false,
				})
			});

		Eliminated
	} {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReveal.AsStr(), Payload)
				.map_err(|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: Error,
					}
				});
		},

		None => {},
	}

	dev_log!(
		"output",
		"warn: [OutputProvider] Channel '{}' not found for close.",
		ChannelIdentifier
	);

	Ok(())
}

/// `ReactorOutput` mode: sends a typed `SetVisibility { visible: false }`
/// command, then emits `OutputReveal` after the actor replies.
#[cfg(feature = "ReactorOutput")]
pub(crate) async fn Fn<F>(
	Channels: &ChannelsState,

	ChannelIdentifier: &str,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match {
		let Eliminated: Option<Value> =
			Channels.SetVisibility(ChannelIdentifier, false).await.map(|()| {
				// Re-use OutputReveal with `preserveFocus: true` and
				// `visible: false` to push the updated visibility state -
				// SkyEvent has no dedicated Hide variant; the renderer's
				// reveal handler is idempotent and reads the latest IsVisible
				// from state.
				json!({
					"channel": ChannelIdentifier,
					"preserveFocus": true,
					"visible": false,
				})
			});

		Eliminated
	} {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReveal.AsStr(), Payload)
				.map_err(|Error| {
					Error_Common::ErrorCommon::UserInterfaceInteraction {
						Reason: Error,
					}
				});
		},

		None => {},
	}

	dev_log!(
		"output",
		"warn: [OutputProvider] Channel '{}' not found for close.",
		ChannelIdentifier
	);

	Ok(())
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};
use super::super::Types::ChannelsState::TypesChannelsStateTypeType as ChannelsState;
