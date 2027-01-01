//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Test::ConcurrentUpdatesSurvive: ConcurrentUpdatesSurvive

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other's writes.
		let State = OutputChannels::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.AddOrUpdate(
						format!("channel{Index}"),

						OutputChannelStateDTO {
							Name:format!("Channel {Index}"),
							Buffer:format!("line{Index}"),
							..Default::default()
						},
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.Count(), 32, "every concurrent add must survive");

		for Index in 0..32 {
			assert_eq!(
				State.Get(&format!("channel{Index}")).expect("channel").Buffer,

				format!("line{Index}")
			);
		}

		// Concurrent appends to one shared channel through cloned handles must
		// all land; the write gate serializes them.
		let mut Appends = Vec::new();

		for _ in 0..32 {
			let State = State.clone();

			Appends.push(tokio::spawn(async move {
				State.OutputChannels.RecordAppend("shared", "x").await;
			}));
		}

		for Task in Appends {
			Task.await.expect("append task");
		}

		assert_eq!(State.Count(), 33);

		assert_eq!(
			State.Get("shared").map(|Channel| Channel.Buffer.len()),

			Some(32),

			"every concurrent append must survive"
		);

		for Index in 0..32 {
			assert_eq!(
				State.Get(&format!("channel{Index}")).expect("channel").Buffer,

				format!("line{Index}")
			);
		}
	});
}

use crate::ApplicationState::{
	DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels as OutputChannels,
};
