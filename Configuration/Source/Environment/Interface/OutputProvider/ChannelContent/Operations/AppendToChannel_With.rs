//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Operations::AppendToChannel_With: appends `Value` to the named channel, then emits `OutputAppend`

/// Appends `Value` to the named channel, then emits `OutputAppend`.
#[cfg(not(feature = "ReactorOutput"))]
pub(crate) fn Fn<F>(
	Channels: &ChannelsState,

	ChannelIdentifier: &str,

	Value: &str,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match Channels.update(ChannelIdentifier, |_, ChannelState| {
		// Enforce total buffer size limit of 10MB per channel to
		// prevent unbounded memory growth from excessive output
		// accumulation.
		const MaxBufferSize: usize = 10 * 1_048_576;

		if ChannelState.Buffer.len() + Value.len() > MaxBufferSize {
			// Trim from beginning to make room for new content.
			// Keep 1MB headroom to avoid frequent reallocation.
			let KeepBudget: usize = MaxBufferSize
				.saturating_sub(Value.len())
				.saturating_sub(1_048_576);

			let mut TrimSize: usize =
				ChannelState.Buffer.len().saturating_sub(KeepBudget);

			while TrimSize > 0
				&& !ChannelState.Buffer.is_char_boundary(TrimSize)
			{
				TrimSize -= 1;
			}

			if TrimSize > 0 {
				let _ = ChannelState.Buffer.drain(..TrimSize);
			}
		}

		let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

		Out.Text(&ChannelState.Buffer);

		Out.Text(Value);

		ChannelState.Buffer = Out.Finish();
	}) {
		Some(()) => {
			// Build the payload after the latch is released: copying the
			// appended text into JSON inside the update closure held the
			// channel latch for the copy.
			let Payload =
				json!({ "channel": ChannelIdentifier, "text": Value });

			return Emit(SkyEvent::Enum::OutputAppend.AsStr(), Payload)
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
		"warn: [OutputProvider] Channel '{}' not found for append.",
		ChannelIdentifier
	);

	Ok(())
}

/// `ReactorOutput` mode: sends a typed `AppendContent` command to the output
/// channels reactor, then emits `OutputAppend` after the actor replies.
#[cfg(feature = "ReactorOutput")]
pub(crate) async fn Fn<F>(
	Channels: &ChannelsState,

	ChannelIdentifier: &str,

	Value: &str,

	Emit: F,
) -> Result<(), Error_Common::ErrorCommon>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match Channels.AppendContent(ChannelIdentifier, Value).await {
		Some(()) => {
			// Build the payload after the actor's reply: no snapshot guard or
			// write gate is held across the emit.
			let Payload =
				json!({ "channel": ChannelIdentifier, "text": Value });

			return Emit(SkyEvent::Enum::OutputAppend.AsStr(), Payload)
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
		"warn: [OutputProvider] Channel '{}' not found for append.",
		ChannelIdentifier
	);

	Ok(())
}

use std::sync::Arc;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};
use super::super::Types::ChannelsState::TypesChannelsStateTypeType as ChannelsState;
