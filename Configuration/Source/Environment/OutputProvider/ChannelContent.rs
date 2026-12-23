//! # LibraryMountain::Environment::OutputProvider::ChannelContent: output channel content mutations
//!
//! ## Contract
//!
//! - `AppendToChannel(<Env>, <ChannelID>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: rejects values over 1 MB, appends to the channel
//!   buffer, trims the head when the buffer would exceed 10 MB, then emits
//!   `OutputAppend`.
//! - `ReplaceChannelContent(<Env>, <ChannelID>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: replaces the buffer and emits `OutputReplace`.
//! - `ClearChannel(<Env>, <ChannelID>) -> Result<(), Error_Common::Enum>`:
//!   clears the buffer and emits `OutputClear`.
//! - `MUST` emit only after the `OutputChannels` guard is released (mechanism:
//!   the helper returns the payload out of `update` and emits after it; the
//!   re-entrancy tests cover all three operations).
//! - Refuses an append value over 1 MB with `InvalidArgument` (mechanism:
//!   `Result`); an unknown channel logs and returns `Ok(())`; emit failures map
//!   to `UserInterfaceInteraction`.
//!
//! ## Limits
//!
//! - The 10 MB cap is enforced on append: the head is trimmed to leave 1 MB of
//!   headroom below the cap after the new value fits, and the trim lands on a
//!   UTF-8 character boundary. A buffer that was already over the cap before
//!   this call is trimmed down to the same budget.
//! - Only `AppendToChannel` enforces the 1 MB per-append limit; the private
//!   helpers accept any length.
//! - `ReplaceChannelContent` and `ClearChannel` impose no value size cap.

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

/// Appends text to an output channel.
/// Includes buffer size validation to prevent memory exhaustion.
pub(super) async fn AppendToChannel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	value:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Appending to channel: '{}'",
		channel_identifier
	);

	// Validate input size to prevent memory exhaustion
	if value.len() > 1_048_576 {
		// 1MB limit per append
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"Value".into(),
			Reason:"Append value exceeds maximum size of 1MB".into(),
		});
	}

	AppendToChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		&value,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	)
}

/// Replaces the entire content of an output channel.
pub(super) async fn ReplaceChannelContent(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	value:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Replacing content of channel: '{}'",
		channel_identifier
	);

	ReplaceChannel(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		&value,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	)
}

/// Clears all content from an output channel.
pub(super) async fn ClearChannel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Clearing channel: '{}'",
		channel_identifier
	);

	ClearChannel_With(
		&env.ApplicationState.Feature.OutputChannels.OutputChannels,
		&channel_identifier,
		|Event, Payload| {
			env.ApplicationHandle
				.emit(Event, Payload)
				.map_err(|Error| Error.to_string())
		},
	)
}

/// Appends `Value` to the named channel, then emits `OutputAppend`.
fn AppendToChannel_With<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	Value:&str,

	Emit:F,
) -> Result<(), Error_Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	match Channels.update(ChannelIdentifier, |_, ChannelState| {
		// Enforce total buffer size limit of 10MB per channel to
		// prevent unbounded memory growth from excessive output
		// accumulation.
		const MaxBufferSize:usize = 10 * 1_048_576;

		if ChannelState.Buffer.len() + Value.len() > MaxBufferSize {
			// Trim from beginning to make room for new content.
			// Keep 1MB headroom to avoid frequent reallocation.
			let KeepBudget:usize = MaxBufferSize
				.saturating_sub(Value.len())
				.saturating_sub(1_048_576);

			let mut TrimSize:usize =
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

		let mut Out = Hosted::Text::Builder::New();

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
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:Error,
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

/// Replaces the buffer of the named channel, then emits `OutputReplace`.
fn ReplaceChannel<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	Value:&str,

	Emit:F,
) -> Result<(), Error_Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> =
		Channels.update(ChannelIdentifier, |_, ChannelState| {
			ChannelState.Buffer = Value.to_string();

			json!({ "channel": ChannelIdentifier, "content": Value })
		});

	match Payload {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReplace.AsStr(), Payload)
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
		"warn: [OutputProvider] Channel '{}' not found for replace.",
		ChannelIdentifier
	);

	Ok(())
}

/// Clears the buffer of the named channel, then emits `OutputClear`.
fn ClearChannel_With<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	Emit:F,
) -> Result<(), Error_Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> =
		Channels.update(ChannelIdentifier, |_, ChannelState| {
			ChannelState.Buffer.clear();

			json!({ "channel": ChannelIdentifier })
		});

	match Payload {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputClear.AsStr(), Payload).map_err(
				|Error| {
					Error_Common::Enum::UserInterfaceInteraction {
						Reason:Error,
					}
				},
			);
		},

		None => {},
	}

	dev_log!(
		"output",
		"warn: [OutputProvider] Channel '{}' not found for clear.",
		ChannelIdentifier
	);

	Ok(())
}

#[cfg(test)]
mod Test {
	use std::time::Duration;

	use bbtree::BBTreeMap;
	use serde_json::Value;

	use super::{
		AppendToChannel_With,
		ChannelsState,
		ClearChannel_With,
		ReplaceChannel,
	};
	use crate::ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO;

	/// A helper that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const Bound:Duration = Duration::from_secs(2);

	/// Builds a one-entry channel map whose `"build"` channel holds `Buffer`.
	fn ChannelState(Buffer:&str) -> ChannelsState {
		let Channels = std::sync::Arc::new(BBTreeMap::new());

		let _ = Channels.insert(
			"build".to_string(),
			OutputChannelStateDTO {
				Buffer:Buffer.to_string(),
				..Default::default()
			},
		);

		Channels
	}

	/// `OutputAppend` reaches the output provider, which re-reads
	/// `OutputChannels` to answer. Tauri delivers the event to listeners on the
	/// emitting thread, so the listener below runs inside `emit`; if the helper
	/// still holds that guard, both wait forever.
	#[tokio::test]
	async fn append_channel_survives_a_listener_that_reenters_the_guard() {
		let Channels = ChannelState("");

		let Observer = std::sync::Arc::clone(&Channels);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerChannels = std::sync::Arc::clone(&Channels);

			let Result = AppendToChannel_With(
				&Channels,
				"build",
				"hello",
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
				.expect("append held OutputChannels across emit")
				.expect("append thread panicked")
		);

		assert_eq!(
			Observer.read("build", |_, State| State.Buffer.clone()),
			Some("hello".to_string())
		);
	}

	/// The same shape for `OutputReplace`.
	#[tokio::test]
	async fn replace_channel_survives_a_listener_that_reenters_the_guard() {
		let Channels = ChannelState("old");

		let Observer = std::sync::Arc::clone(&Channels);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerChannels = std::sync::Arc::clone(&Channels);

			let Result = ReplaceChannel(
				&Channels,
				"build",
				"fresh",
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
				.expect("replace held OutputChannels across emit")
				.expect("replace thread panicked")
		);

		assert_eq!(
			Observer.read("build", |_, State| State.Buffer.clone()),
			Some("fresh".to_string())
		);
	}

	/// The same shape for `OutputClear`.
	#[tokio::test]
	async fn clear_channel_survives_a_listener_that_reenters_the_guard() {
		let Channels = ChannelState("stale");

		let Observer = std::sync::Arc::clone(&Channels);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerChannels = std::sync::Arc::clone(&Channels);

			let Result = ClearChannel_With(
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
				.expect("clear held OutputChannels across emit")
				.expect("clear thread panicked")
		);

		assert!(
			Observer
				.read("build", |_, State| State.Buffer.is_empty())
				.unwrap_or(false)
		);
	}
}
