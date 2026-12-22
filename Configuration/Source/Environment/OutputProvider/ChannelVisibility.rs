//! # LibraryMountain::Environment::OutputProvider::ChannelVisibility: output channel visibility
//!
//! ## Contract
//!
//! - `RevealChannel(<Env>, <ChannelID>, <PreserveFocus>) -> Result<(),
//!   Error_Common::Enum>`: sets `IsVisible = true` and emits `OutputReveal`
//!   with `preserveFocus`.
//! - `CloseChannel(<Env>, <ChannelID>) -> Result<(), Error_Common::Enum>`: sets
//!   `IsVisible = false` and emits `OutputReveal` with `preserveFocus: true`
//!   and `visible: false`.
//! - `MUST` emit only after the `OutputChannels` guard is released (mechanism:
//!   the payload is returned out of `update` and emitted after it; the
//!   re-entrancy tests cover both paths).
//! - Refuses an unknown channel by logging and returning `Ok(())`; emit
//!   failures map to `UserInterfaceInteraction` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Close reuses `OutputReveal`; there is no dedicated hide event.
//! - Close keeps the channel and its buffered lines in state.

use std::sync::Arc;

use bbtree::BBTreeMap;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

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
pub(super) async fn RevealChannel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	preserve_focus:bool,
) -> Result<(), Error_Common::Enum> {

	dev_log!(
		"output",

		"[OutputProvider] Revealing channel: '{}'",

		channel_identifier
	);

	RevealChannel_With(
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
/// `DisposeChannel` instead.
pub(super) async fn CloseChannel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,
) -> Result<(), Error_Common::Enum> {

	dev_log!(
		"output",

		"[OutputProvider] Closing channel: '{}'",

		channel_identifier
	);

	CloseChannel_With(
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
fn RevealChannel_With<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	PreserveFocus:bool,

	Emit:F,
) -> Result<(), Error_Common::Enum>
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

/// Marks the named channel hidden, then emits `OutputReveal`.
fn CloseChannel_With<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	Emit:F,
) -> Result<(), Error_Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {

	let Payload:Option<Value> =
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

	match Payload {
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

	use super::{ChannelsState, CloseChannel_With, RevealChannel_With};

	use crate::ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO;

	/// A helper that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const Bound:Duration = Duration::from_secs(2);

	/// Builds a one-entry channel map whose `"build"` channel starts with
	/// `Visible`.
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

			let Result = RevealChannel_With(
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

		assert!(
			tokio::time::timeout(Bound, Receiver)
				.await
				.expect("reveal held OutputChannels across emit")
				.expect("reveal thread panicked")
		);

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

			let Result = CloseChannel_With(
				&Channels,

				"build",

				|_Event, _Payload:Value| {
					let _ = ListenerChannels.contains_key("build");

					Ok(())
				},
			);

			let _ = Sender.send(Result.is_ok());
		});

		assert!(
			tokio::time::timeout(Bound, Receiver)
				.await
				.expect("close held OutputChannels across emit")
				.expect("close thread panicked")
		);

		assert!(
			!Observer.read("build", |_, State| State.IsVisible).unwrap_or(true)
		);
	}
}
