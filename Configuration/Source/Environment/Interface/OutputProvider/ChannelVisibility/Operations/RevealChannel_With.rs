//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Operations::RevealChannel_With: leaf

/// Marks the named channel visible, then emits `OutputReveal`.
#[cfg(not(feature = "ReactorOutput"))]
pub(crate) fn Fn<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	PreserveFocus:bool,

	Emit:F,
) -> Result<(), Error_Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {

	// One visible output channel at a time: hide every other row before marking
	// this one visible so Close/Dispose report the real owner. Done before the
	// target update because `update` holds the map's write lock.
	let Others:Vec<String> = Channels
		.range_cloned::<String, _>(..)
		.map(|(Identifier, _)| Identifier)
		.filter(|Identifier| Identifier != ChannelIdentifier)
		.collect();

	for Other in Others {
		let _ = Channels.update(Other.as_str(), |_, State| {
			State.IsVisible = false;
		});
	}

	match {
		let Eliminated:Option<Value> =
			Channels.update(ChannelIdentifier, |_, ChannelState| {
				ChannelState.IsVisible = true;

				json!({
					"channel": ChannelIdentifier,
					"preserveFocus": PreserveFocus,
				})
			});

		Eliminated
	} {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReveal.AsStr(), Payload)
				.map_err(|Error| {
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:Error,
					}
				});
		},

		None => {},
	}

	dev_log!(
		"output",

		"warn: [OutputProvider] Channel '{}' not found for reveal.",

		ChannelIdentifier
	);

	Ok(())
}

/// `ReactorOutput` mode: sends one typed `Reveal` command that hides every
/// other channel and marks the named one visible, then emits `OutputReveal`
/// after the actor replies.
#[cfg(feature = "ReactorOutput")]
pub(crate) async fn Fn<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	PreserveFocus:bool,

	Emit:F,
) -> Result<(), Error_Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {

	match {
		let Eliminated:Option<Value> =
			Channels.Reveal(ChannelIdentifier).await.map(|()| {
				json!({
					"channel": ChannelIdentifier,
					"preserveFocus": PreserveFocus,
				})
			});

		Eliminated
	} {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReveal.AsStr(), Payload)
				.map_err(|Error| {
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:Error,
					}
				});
		},

		None => {},
	}

	dev_log!(
		"output",

		"warn: [OutputProvider] Channel '{}' not found for reveal.",

		ChannelIdentifier
	);

	Ok(())
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _, SkyEvent},
};

use serde_json::{Value, json};

use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

use super::super::Types::ChannelsState::Type as ChannelsState;
