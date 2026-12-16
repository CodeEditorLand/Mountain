//! # Output Channel Visibility Helpers
//!
//! Internal helper functions for output channel UI visibility operations.
//! These are not public API - they are called by the main provider
//! implementation.
//!
//! Each helper flips `IsVisible` and builds its event payload while the
//! `OutputChannels` guard is held, drops the guard, and only then emits: Tauri
//! delivers an event to Rust listeners on the emitting thread, so a listener
//! that re-enters `OutputChannels` would otherwise deadlock against the
//! helper's own guard.

use std::sync::Arc;

use bbtree::BBTreeMap;
use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

/// The shared channel map owned by `OutputChannelState`.
type ChannelsState = Arc<BBTreeMap<String, OutputChannelStateDTO>>;

/// Reveals an output channel in the UI.
pub(super) async fn reveal_channel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	preserve_focus:bool,
) -> Result<(), Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Revealing channel: '{}'",
		channel_identifier
	);

	RevealChannel(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		preserve_focus,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	)
}

/// Closes the view of an output channel in the UI. Hides the channel
/// (mutates `IsVisible` in `ApplicationState`) and emits a Sky event
/// so the renderer can collapse the panel; the channel itself stays
/// in state with its buffered lines so a later `reveal` can re-open
/// it without losing content. To remove the channel entirely, use
/// `dispose_channel` instead.
pub(super) async fn close_channel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Closing channel: '{}'",
		channel_identifier
	);

	CloseChannel(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	)
}

/// Marks the named channel visible, then emits `OutputReveal`.
fn RevealChannel<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	PreserveFocus:bool,

	Emit:F,
) -> Result<(), Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> =
		Channels.update(ChannelIdentifier, |_, ChannelState| {
			ChannelState.IsVisible = true;

			json!({
				"channel": ChannelIdentifier,
				"preserveFocus": PreserveFocus,
			})
		});

	match Payload {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReveal.AsStr(), Payload)
				.map_err(|Error| {
					Common::Enum::UserInterfaceInteraction { Reason:Error }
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

/// Marks the named channel hidden, then emits `OutputReveal`.
fn CloseChannel<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	Emit:F,
) -> Result<(), Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> =
		Channels.update(ChannelIdentifier, |_, ChannelState| {
			ChannelState.IsVisible = false;

			// Re-use OutputReveal with `PreserveFocus: false` to push
			// the updated visibility state - SkyEvent doesn't yet have
			// a dedicated Hide variant; the renderer's reveal handler
			// is idempotent and reads the latest IsVisible from state.
			json!({
				"channel": ChannelIdentifier,
				"preserveFocus": true,
				"visible": false,
			})
		});

	match Payload {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReveal.AsStr(), Payload)
				.map_err(|Error| {
					Common::Enum::UserInterfaceInteraction { Reason:Error }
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

#[cfg(test)]
mod Test {

	use std::time::Duration;

	use bbtree::BBTreeMap;
	use serde_json::Value;

	use super::{ChannelsState, CloseChannel, RevealChannel};
	use crate::ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO;

	/// A helper that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const BOUND:Duration = Duration::from_secs(2);

	fn ChannelState(Visible:bool) -> ChannelsState {
		let Channels = std::sync::Arc::new(BBTreeMap::new());

		let _ = Channels.insert(
			"build".to_string(),
			OutputChannelStateDTO { IsVisible:Visible, ..Default::default() },
		);

		Channels
	}

	/// `OutputReveal` reaches the output provider, which re-reads
	/// `OutputChannels` to answer. Tauri delivers the event to listeners on the
	/// emitting thread, so the listener below runs inside `emit`; if the helper
	/// still holds that guard, both wait forever.
	#[tokio::test]
	async fn reveal_channel_survives_a_listener_that_reenters_the_guard() {
		let Channels = ChannelState(false);

		let Observer = std::sync::Arc::clone(&Channels);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerChannels = std::sync::Arc::clone(&Channels);

			let Result = RevealChannel(
				&Channels,
				"build",
				true,
				|_Event, _Payload:Value| {
					let _ = ListenerChannels.contains_key("build");

					Ok(())
				},
			);

			let _ = Sender.send(Result.is_ok());
		});

		let Emitted = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("reveal held OutputChannels across emit")
			.expect("reveal thread panicked");

		assert!(Emitted);

		assert!(
			Observer.read("build", |_, State| State.IsVisible).unwrap_or(false)
		);
	}

	/// The same shape for `OutputReveal` emitted by the close path.
	#[tokio::test]
	async fn close_channel_survives_a_listener_that_reenters_the_guard() {
		let Channels = ChannelState(true);

		let Observer = std::sync::Arc::clone(&Channels);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerChannels = std::sync::Arc::clone(&Channels);

			let Result =
				CloseChannel(&Channels, "build", |_Event, _Payload:Value| {
					let _ = ListenerChannels.contains_key("build");

					Ok(())
				});

			let _ = Sender.send(Result.is_ok());
		});

		let Emitted = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("close held OutputChannels across emit")
			.expect("close thread panicked");

		assert!(Emitted);

		assert!(
			!Observer.read("build", |_, State| State.IsVisible).unwrap_or(true)
		);
	}
}
