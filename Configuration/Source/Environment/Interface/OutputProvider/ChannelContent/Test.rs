//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent::Test: tests

/// A helper that holds the guard across `emit` blocks forever, so the bound
/// is what turns the hang into a failure instead of a stuck suite.
const Bound:Duration = Duration::from_secs(2);

/// Builds a one-entry channel map whose `"build"` channel holds `Buffer`.
#[cfg(not(feature = "ReactorOutput"))]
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
#[cfg(not(feature = "ReactorOutput"))]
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
#[cfg(not(feature = "ReactorOutput"))]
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
#[cfg(not(feature = "ReactorOutput"))]
#[tokio::test]
async fn clear_channel_survives_a_listener_that_reenters_the_guard() {

	let Channels = ChannelState("stale");

	let Observer = std::sync::Arc::clone(&Channels);

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	std::thread::spawn(move || {
		let ListenerChannels = std::sync::Arc::clone(&Channels);

		let Result =
			ClearChannel_With(&Channels, "build", |_Event, _Payload:Value| {
				let _ = ListenerChannels.contains_key("build");

				Ok(())
			});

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

/// `ReactorOutput` mode: builds a handle holding one `"build"` channel.
#[cfg(feature = "ReactorOutput")]
async fn ChannelState(Buffer:&str) -> ChannelsState {

	let Channels = ChannelsState::new();

	Channels
		.AddOrUpdate(
			"build".to_string(),

			OutputChannelStateDTO {
				Buffer:Buffer.to_string(),
				..Default::default()
			},
		)
		.await;

	Channels
}

/// `ReactorOutput` mode: the listener re-enters the snapshot after the actor's
/// reply, so no write gate or snapshot borrow is held across `emit`.
#[cfg(feature = "ReactorOutput")]
#[tokio::test]
async fn append_channel_survives_a_listener_that_reenters_the_snapshot() {

	let Channels = ChannelState("").await;

	let Listener = Channels.clone();

	let TaskChannels = Channels.clone();

	assert!(
		tokio::time::timeout(
			Bound,

			tokio::spawn(async move {
				AppendToChannel_With(
					&TaskChannels,

					"build",

					"hello",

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
		.expect("append held OutputChannels across emit")
		.expect("append task panicked")
		.is_ok()
	);

	assert_eq!(
		Channels.clone().Read(|Stored| {
			Stored.get("build").map(|State| State.Buffer.clone())
		}),

		Some("hello".to_string())
	);
}

/// `ReactorOutput` mode: the same shape for `OutputReplace`.
#[cfg(feature = "ReactorOutput")]
#[tokio::test]
async fn replace_channel_survives_a_listener_that_reenters_the_snapshot() {

	let Channels = ChannelState("old").await;

	let Listener = Channels.clone();

	let TaskChannels = Channels.clone();

	assert!(
		tokio::time::timeout(
			Bound,

			tokio::spawn(async move {
				ReplaceChannel(
					&TaskChannels,

					"build",

					"fresh",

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
		.expect("replace held OutputChannels across emit")
		.expect("replace task panicked")
		.is_ok()
	);

	assert_eq!(
		Channels.clone().Read(|Stored| {
			Stored.get("build").map(|State| State.Buffer.clone())
		}),

		Some("fresh".to_string())
	);
}

/// `ReactorOutput` mode: the same shape for `OutputClear`.
#[cfg(feature = "ReactorOutput")]
#[tokio::test]
async fn clear_channel_survives_a_listener_that_reenters_the_snapshot() {

	let Channels = ChannelState("stale").await;

	let Listener = Channels.clone();

	let TaskChannels = Channels.clone();

	assert!(
		tokio::time::timeout(
			Bound,

			tokio::spawn(async move {
				ClearChannel_With(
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
		.expect("clear held OutputChannels across emit")
		.expect("clear task panicked")
		.is_ok()
	);

	assert!(
		Channels
			.clone()
			.Read(|Stored| {
				Stored.get("build").map(|State| State.Buffer.is_empty())
			})
			.unwrap_or(false)
	);
}

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::{Value, json};

use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

use super::{
	Operations::{
		AppendToChannel_With::Fn as AppendToChannel_With,
		ClearChannel_With::Fn as ClearChannel_With,
		ReplaceChannel::Fn as ReplaceChannel,
	},
	Types::ChannelsState::TypesChannelsStateTypeType as ChannelsState,
};
