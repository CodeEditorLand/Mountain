//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Test::ContentCommandsPreserveSemantics: ContentCommandsPreserveSemantics

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = OutputChannels::default();

		let Handle = &State.OutputChannels;

		State
			.AddOrUpdate(
				"build".to_string(),

				OutputChannelStateDTO {
					Name:"Build".to_string(),
					..Default::default()
				},
			)
			.await;

		// Provider content operations apply only to existing channels.
		assert_eq!(Handle.AppendContent("build", "hello").await, Some(()));

		assert_eq!(
			State.Get("build").map(|Channel| Channel.Buffer),

			Some("hello".to_string())
		);

		assert_eq!(Handle.AppendContent("missing", "x").await, None);

		assert!(!State.Contains("missing"));

		assert_eq!(Handle.ReplaceContent("build", "fresh").await, Some(()));

		assert_eq!(
			State.Get("build").map(|Channel| Channel.Buffer),

			Some("fresh".to_string())
		);

		assert_eq!(Handle.ReplaceContent("missing", "x").await, None);

		assert_eq!(Handle.ClearContent("build").await, Some(()));

		assert_eq!(
			State.Get("build").map(|Channel| Channel.Buffer),

			Some(String::new())
		);

		assert_eq!(Handle.ClearContent("missing").await, None);

		// Visibility commands and reveal semantics.
		assert_eq!(Handle.SetVisibility("build", true).await, Some(()));

		assert_eq!(
			State.Get("build").map(|Channel| Channel.IsVisible),

			Some(true)
		);

		assert_eq!(Handle.SetVisibility("missing", true).await, None);

		State
			.AddOrUpdate(
				"other".to_string(),

				OutputChannelStateDTO {
					Name:"Other".to_string(),
					IsVisible:true,
					..Default::default()
				},
			)
			.await;

		assert_eq!(Handle.Reveal("build").await, Some(()));

		assert_eq!(
			State.Get("other").map(|Channel| Channel.IsVisible),

			Some(false)
		);

		assert_eq!(
			State.Get("build").map(|Channel| Channel.IsVisible),

			Some(true)
		);

		// Revealing an unknown channel still hides every other channel, then
		// reports that the target was absent.
		assert_eq!(Handle.Reveal("missing").await, None);

		assert_eq!(
			State.Get("build").map(|Channel| Channel.IsVisible),

			Some(false)
		);

		assert_eq!(
			State.Get("other").map(|Channel| Channel.IsVisible),

			Some(false)
		);

		// RPC retention: insert default, set name only when empty, append text.
		Handle.Register("rpc".to_string(), "RPC Channel".to_string()).await;

		assert_eq!(
			State.Get("rpc").map(|Channel| Channel.Name),

			Some("RPC Channel".to_string())
		);

		Handle.Register("rpc".to_string(), "Overwrite".to_string()).await;

		assert_eq!(
			State.Get("rpc").map(|Channel| Channel.Name),

			Some("RPC Channel".to_string())
		);

		Handle.RecordAppend("log", "hello").await;

		Handle.RecordAppend("log", " world").await;

		assert_eq!(
			State.Get("log").map(|Channel| Channel.Buffer),

			Some("hello world".to_string())
		);

		Handle.RecordAppend("", "ignored").await;

		Handle.RecordAppend("log", "").await;

		assert!(!State.Contains(""));

		assert_eq!(
			State.Get("log").map(|Channel| Channel.Buffer),

			Some("hello world".to_string())
		);

		// Add-if-absent keeps an existing row untouched and inserts a new one.
		assert!(
			!Handle
				.AddIfAbsent(
					"build".to_string(),

					OutputChannelStateDTO {
						Buffer:"overwrite".to_string(),
						..Default::default()
					},
				)
				.await
		);

		assert_eq!(
			State.Get("build").map(|Channel| Channel.Buffer),

			Some(String::new())
		);

		assert!(
			Handle
				.AddIfAbsent(
					"fresh".to_string(),

					OutputChannelStateDTO {
						Buffer:"fresh".to_string(),
						..Default::default()
					},
				)
				.await
		);

		assert_eq!(
			State.Get("fresh").map(|Channel| Channel.Buffer),

			Some("fresh".to_string())
		);
	});
}

use crate::ApplicationState::{
	DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels as OutputChannels,
};
