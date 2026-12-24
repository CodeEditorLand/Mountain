//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Test: tests


	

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

use std::sync::Arc;
use bbtree::BBTreeMap;
use Common::{Error::Common as Error_Common, IPC::SkyEvent};
use serde_json::{Value, json};
use tauri::Emitter;
use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

use super::Types::ChannelsState::Type as ChannelsState;
use super::Operations::AppendToChannel_With::Fn as AppendToChannel_With;
use super::Operations::ReplaceChannel::Fn as ReplaceChannel;
use super::Operations::ClearChannel_With::Fn as ClearChannel_With;

	use std::time::Duration;
