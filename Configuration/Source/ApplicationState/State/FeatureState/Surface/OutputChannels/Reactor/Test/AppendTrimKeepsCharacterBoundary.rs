//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Test::AppendTrimKeepsCharacterBoundary: AppendTrimKeepsCharacterBoundary

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = OutputChannels::default();

		let Handle = &State.OutputChannels;

		const Megabyte:usize = 1_048_576;

		// The trim target lands in the middle of the two-byte `é`; the actor
		// must back up to the previous UTF-8 character boundary.
		let mut Buffer = "a".repeat(Megabyte);

		Buffer.push('é');

		Buffer.push_str(&"b".repeat(8 * Megabyte - 1));

		assert_eq!(Buffer.len(), 9 * Megabyte + 1);

		Handle
			.AddOrUpdate(
				"build".to_string(),

				OutputChannelStateDTO { Buffer, ..Default::default() },
			)
			.await;

		let Value = "x".repeat(Megabyte);

		assert_eq!(Handle.AppendContent("build", &Value).await, Some(()));

		let Stored = State.Get("build").expect("channel");

		assert!(
			Stored.Buffer.starts_with('é'),

			"trim must land on a character boundary"
		);

		assert!(Stored.Buffer.ends_with(&Value));

		assert_eq!(Stored.Buffer.len(), 9 * Megabyte + 1);

		assert!(Stored.Buffer.len() <= 10 * Megabyte);
	});
}

use crate::ApplicationState::{
	DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels as OutputChannels,
};
