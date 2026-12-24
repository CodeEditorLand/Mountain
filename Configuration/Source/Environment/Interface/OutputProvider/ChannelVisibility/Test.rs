//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Test: tests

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

use super::Types::ChannelsState::Type as ChannelsState;
use super::Operations::RevealChannel_With::Fn as RevealChannel_With;
use super::Operations::CloseChannel_With::Fn as CloseChannel_With;

	use std::time::Duration;


	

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
