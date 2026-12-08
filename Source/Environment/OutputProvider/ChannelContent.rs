//! # Output Channel Content Helpers
//!
//! Internal helper functions for output channel content manipulation.
//! These are not public API - they are called by the main provider
//! implementation.
//!
//! Each helper builds its event payload while the `OutputChannels` guard is
//! held, drops the guard, and only then emits: Tauri delivers an event to Rust
//! listeners on the emitting thread, so a listener that re-enters
//! `OutputChannels` would otherwise deadlock against the helper's own guard.

use std::{collections::HashMap, sync::Arc};

use parking_lot::Mutex;
use CommonLibrary::{Error::Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

/// The shared channel map owned by `OutputChannelState`.
type ChannelsState = Arc<Mutex<HashMap<String, OutputChannelStateDTO>>>;

/// Appends text to an output channel.
/// Includes buffer size validation to prevent memory exhaustion.
pub(super) async fn append_to_channel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	value:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Appending to channel: '{}'",
		channel_identifier
	);

	// Validate input size to prevent memory exhaustion
	if value.len() > 1_048_576 {
		// 1MB limit per append
		return Err(Common::Enum::InvalidArgument {
			ArgumentName:"Value".into(),
			Reason:"Append value exceeds maximum size of 1MB".into(),
		});
	}

	AppendToChannel(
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
pub(super) async fn replace_channel_content(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,

	value:String,
) -> Result<(), Common::Enum> {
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
pub(super) async fn clear_channel(
	env:&crate::Environment::MountainEnvironment::MountainEnvironment,

	channel_identifier:String,
) -> Result<(), Common::Enum> {
	dev_log!(
		"output",
		"[OutputProvider] Clearing channel: '{}'",
		channel_identifier
	);

	ClearChannel(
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
fn AppendToChannel<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	Value:&str,

	Emit:F,
) -> Result<(), Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> = {
		let mut ChannelsGuard = Channels.lock();

		match ChannelsGuard.get_mut(ChannelIdentifier) {
			Some(ChannelState) => {
				// Enforce total buffer size limit of 10MB per channel to
				// prevent unbounded memory growth from excessive output
				// accumulation.
				const MAX_BUFFER_SIZE:usize = 10 * 1_048_576;

				if ChannelState.Buffer.len() + Value.len() > MAX_BUFFER_SIZE {
					// Trim from beginning to make room for new content.
					// Keep 1MB headroom to avoid frequent reallocation.
					let TrimSize:usize = Value.len() + 1_048_576;

					if ChannelState.Buffer.len() > TrimSize {
						let _ = ChannelState.Buffer.drain(..TrimSize);
					}
				}

				ChannelState.Buffer.push_str(Value);

				Some(json!({ "channel": ChannelIdentifier, "text": Value }))
			},

			None => None,
		}
	};

	match Payload {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputAppend.AsStr(), Payload)
				.map_err(|Error| {
					Common::Enum::UserInterfaceInteraction { Reason:Error }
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
) -> Result<(), Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> = {
		let mut ChannelsGuard = Channels.lock();

		match ChannelsGuard.get_mut(ChannelIdentifier) {
			Some(ChannelState) => {
				ChannelState.Buffer = Value.to_string();

				Some(json!({ "channel": ChannelIdentifier, "content": Value }))
			},

			None => None,
		}
	};

	match Payload {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputReplace.AsStr(), Payload)
				.map_err(|Error| {
					Common::Enum::UserInterfaceInteraction { Reason:Error }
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
fn ClearChannel<F>(
	Channels:&ChannelsState,

	ChannelIdentifier:&str,

	Emit:F,
) -> Result<(), Common::Enum>
where
	F: Fn(&str, Value) -> Result<(), String>, {
	let Payload:Option<Value> = {
		let mut ChannelsGuard = Channels.lock();

		match ChannelsGuard.get_mut(ChannelIdentifier) {
			Some(ChannelState) => {
				ChannelState.Buffer.clear();

				Some(json!({ "channel": ChannelIdentifier }))
			},

			None => None,
		}
	};

	match Payload {
		Some(Payload) => {
			return Emit(SkyEvent::Enum::OutputClear.AsStr(), Payload).map_err(
				|Error| Common::Enum::UserInterfaceInteraction { Reason:Error },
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

	use serde_json::Value;
	use parking_lot::Mutex;

	use super::{AppendToChannel, ChannelsState, ClearChannel, ReplaceChannel};
	use crate::ApplicationState::DTO::OutputChannelStateDTO::OutputChannelStateDTO;

	/// A helper that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const BOUND:Duration = Duration::from_secs(2);

	fn ChannelState(Buffer:&str) -> ChannelsState {
		std::sync::Arc::new(Mutex::new(std::collections::HashMap::from([(
			"build".to_string(),
			OutputChannelStateDTO {
				Buffer:Buffer.to_string(),
				..Default::default()
			},
		)])))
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

			let Result = AppendToChannel(
				&Channels,
				"build",
				"hello",
				|_Event, _Payload:Value| {
					let Reentered = ListenerChannels.lock();

					let _ = Reentered.len();

					Ok(())
				},
			);

			let _ = Sender.send(Result.is_ok());
		});

		let Emitted = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("append held OutputChannels across emit")
			.expect("append thread panicked");

		assert!(Emitted);

		assert_eq!(Observer.lock()["build"].Buffer, "hello");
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
					let Reentered = ListenerChannels.lock();

					let _ = Reentered.len();

					Ok(())
				},
			);

			let _ = Sender.send(Result.is_ok());
		});

		let Emitted = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("replace held OutputChannels across emit")
			.expect("replace thread panicked");

		assert!(Emitted);

		assert_eq!(Observer.lock()["build"].Buffer, "fresh");
	}

	/// The same shape for `OutputClear`.
	#[tokio::test]
	async fn clear_channel_survives_a_listener_that_reenters_the_guard() {
		let Channels = ChannelState("stale");

		let Observer = std::sync::Arc::clone(&Channels);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerChannels = std::sync::Arc::clone(&Channels);

			let Result =
				ClearChannel(&Channels, "build", |_Event, _Payload:Value| {
					let Reentered = ListenerChannels.lock();

					let _ = Reentered.len();

					Ok(())
				});

			let _ = Sender.send(Result.is_ok());
		});

		let Emitted = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("clear held OutputChannels across emit")
			.expect("clear thread panicked");

		assert!(Emitted);

		assert!(Observer.lock()["build"].Buffer.is_empty());
	}
}
