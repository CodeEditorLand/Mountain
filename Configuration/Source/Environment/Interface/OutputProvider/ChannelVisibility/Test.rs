//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility::Test: tests

/// A helper that holds the guard across `emit` blocks forever, so the bound
/// is what turns the hang into a failure instead of a stuck suite.
const Bound:Duration = Duration::from_secs(2);

/// Builds a one-entry channel map whose `"build"` channel starts with
/// `Visible`.
#[cfg(not(feature = "ReactorOutput"))]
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
#[cfg(not(feature = "ReactorOutput"))]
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
#[cfg(not(feature = "ReactorOutput"))]
#[tokio::test]
async fn close_channel_survives_a_listener_that_reenters_the_guard() {

	let Channels = ChannelState(true);

	let Observer = std::sync::Arc::clone(&Channels);

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	std::thread::spawn(move || {
		let ListenerChannels = std::sync::Arc::clone(&Channels);

		let Result =
			CloseChannel_With(&Channels, "build", |_Event, _Payload:Value| {
				let _ = ListenerChannels.contains_key("build");

				Ok(())
			});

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

/// `ReactorOutput` mode: builds a handle holding one `"build"` channel.
#[cfg(feature = "ReactorOutput")]
async fn ChannelState(Visible:bool) -> ChannelsState {

	let Channels = ChannelsState::new();

	Channels
		.AddOrUpdate(
			"build".to_string(),

			OutputChannelStateDTO { IsVisible:Visible, ..Default::default() },
		)
		.await;

	Channels
}

/// `ReactorOutput` mode: the listener re-enters the snapshot after the actor's
/// reply, so no write gate or snapshot borrow is held across `emit`.
#[cfg(feature = "ReactorOutput")]
#[tokio::test]
async fn reveal_channel_survives_a_listener_that_reenters_the_snapshot() {

	let Channels = ChannelState(false).await;

	let Listener = Channels.clone();

	let TaskChannels = Channels.clone();

	assert!(
		tokio::time::timeout(
			Bound,

			tokio::spawn(async move {
				RevealChannel_With(
					&TaskChannels,

					"build",

					true,

					|_Event, _Payload:Value| {
						let _ = Listener
							.Read(|Stored| Stored.contains_key("build"));

						Ok(())
					},
				)
				.await
			})
		)
		.await
		.expect("reveal held OutputChannels across emit")
		.expect("reveal task panicked")
		.is_ok()
	);

	assert!(
		Channels
			.clone()
			.Read(|Stored| Stored.get("build").map(|State| State.IsVisible))
			.unwrap_or(false)
	);
}

/// `ReactorOutput` mode: the same shape for `OutputReveal` emitted by close.
#[cfg(feature = "ReactorOutput")]
#[tokio::test]
async fn close_channel_survives_a_listener_that_reenters_the_snapshot() {

	let Channels = ChannelState(true).await;

	let Listener = Channels.clone();

	let TaskChannels = Channels.clone();

	assert!(
		tokio::time::timeout(
			Bound,

			tokio::spawn(async move {
				CloseChannel_With(
					&TaskChannels,

					"build",

					|_Event, _Payload:Value| {
						let _ = Listener
							.Read(|Stored| Stored.contains_key("build"));

						Ok(())
					},
				)
				.await
			})
		)
		.await
		.expect("close held OutputChannels across emit")
		.expect("close task panicked")
		.is_ok()
	);

	assert!(
		!Channels
			.clone()
			.Read(|Stored| Stored.get("build").map(|State| State.IsVisible))
			.unwrap_or(true)
	);
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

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

use super::{
	Operations::{
		CloseChannel_With::Fn as CloseChannel_With,
		RevealChannel_With::Fn as RevealChannel_With,
	},
	Types::ChannelsState::TypesChannelsStateTypeType as ChannelsState,
};
