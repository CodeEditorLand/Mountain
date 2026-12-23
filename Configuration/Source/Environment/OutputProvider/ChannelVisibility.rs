//! # LibraryMountain::Environment::OutputProvider::ChannelVisibility: output channel visibility
//!
//! ## Contract
//!
//! - `RevealChannel(<Env>, <ChannelID>, <PreserveFocus>) -> Result<(),
//!   Error_Common::Enum>`: sets `IsVisible = true` and emits `OutputReveal`
//!   with `preserveFocus`, then notifies the extension host's
//!   `ExtHostOutputService$setVisibleChannel(ChannelID)`. Every other channel
//!   is marked hidden first, mirroring the single-visible-channel workbench
//!   (`IOutputService` has one active channel).
//! - `CloseChannel(<Env>, <ChannelID>) -> Result<(), Error_Common::Enum>`: sets
//!   `IsVisible = false` and emits `OutputReveal` with `preserveFocus: true`
//!   and `visible: false`, then notifies
//!   `ExtHostOutputService$setVisibleChannel(<remaining visible channel>)`,
//!   which is `null` only when no channel is still marked visible.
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
//! - The extension-host visibility notification is best-effort (a failed send
//!   is logged and never fails the reveal/close). "Visible channel" is the
//!   first `IsVisible` entry by channel id in `OutputChannels`; the workbench
//!   only reports the active channel while the Output view is open, so this is
//!   an approximation when several channels were revealed by different paths.
//!   Dispose sends the remaining visible channel from `ChannelLifecycle`.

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
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

/// The shared channel map owned by `OutputChannelState`.
pub(super) type ChannelsState = Arc<BBTreeMap<String, OutputChannelStateDTO>>;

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

	let Result = RevealChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		preserve_focus,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	);

	if Result.is_ok()
		&& env
			.ApplicationState
			.Feature
			.OutputChannels
			.OutputChannels
			.contains_key(&channel_identifier)
	{
		NotifyVisibleChannel(env, Some(channel_identifier.as_str())).await;
	}

	Result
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

	let Result = CloseChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	);

	if Result.is_ok() {
		let Visible = VisibleChannelOf(
			&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		);

		NotifyVisibleChannel(env, Visible.as_deref()).await;
	}

	Result
}

/// Returns the first channel marked visible in `Channels`, if any.
pub(super) fn VisibleChannelOf(Channels:&ChannelsState) -> Option<String> {
	Channels
		.range_cloned::<String, _>(..)
		.find(|(_, State)| State.IsVisible)
		.map(|(Identifier, _)| Identifier)
}

/// Tells the extension host which output channel is visible; best-effort.
pub(super) async fn NotifyVisibleChannel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:Option<&str>,
) {
	let IPCProvider:Arc<dyn IPC::Provider::Trait> = env.Require();

	let Channel:Value = match channel_identifier {
		Some(Channel) => Value::String(Channel.to_string()),

		None => Value::Null,
	};

	if let Err(Error) = IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),

			format!(
				"{}$setVisibleChannel",
				Target::Enum::ExtHostOutputService.GetTargetPrefix()
			),

			json!([Channel]),
		)
		.await
	{
		dev_log!(
			"output",
			"warn: [OutputProvider] $setVisibleChannel notification failed: \
			 {:?}",
			Error
		);
	}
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
