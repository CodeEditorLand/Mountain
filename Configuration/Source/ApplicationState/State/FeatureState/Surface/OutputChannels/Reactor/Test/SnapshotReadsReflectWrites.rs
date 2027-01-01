//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = OutputChannels::default();

		let Handle = &State.OutputChannels;

		// First async write lazily starts the actor; the snapshot reads below
		// observe the published table.
		State
			.AddOrUpdate(
				"build".to_string(),

				OutputChannelStateDTO {
					Name:"Build".to_string(),
					Buffer:"first".to_string(),
					..Default::default()
				},
			)
			.await;

		assert_eq!(State.Count(), 1);

		assert_eq!(
			State.Get("build").map(|Channel| Channel.Buffer),

			Some("first".to_string())
		);

		// Updating replaces the stored channel in the next snapshot while an
		// already-taken snapshot stays immutable.
		let BeforeUpdate = Handle.Snapshot();

		State
			.AddOrUpdate(
				"build".to_string(),

				OutputChannelStateDTO {
					Name:"Build".to_string(),
					Buffer:"second".to_string(),
					IsVisible:true,
					..Default::default()
				},
			)
			.await;

		assert_eq!(
			BeforeUpdate.get("build").map(|Channel| Channel.Buffer.clone()),

			Some("first".to_string())
		);

		assert_eq!(
			State.Get("build").map(|Channel| Channel.Buffer),

			Some("second".to_string())
		);

		assert!(
			State
				.Get("build")
				.map(|Channel| Channel.IsVisible)
				.unwrap_or(false)
		);

		// Removing drops the row from the latest snapshot.
		State.Remove("build").await;

		assert_eq!(State.Count(), 0);

		assert!(!State.Contains("build"));

		assert!(State.Get("build").is_none());

		assert!(State.GetAll().is_empty());

		// Clearing drops every remaining row.
		State
			.AddOrUpdate(
				"alpha".to_string(),

				OutputChannelStateDTO {
					Name:"Alpha".to_string(),
					..Default::default()
				},
			)
			.await;

		State
			.AddOrUpdate(
				"beta".to_string(),

				OutputChannelStateDTO {
					Name:"Beta".to_string(),
					..Default::default()
				},
			)
			.await;

		assert_eq!(State.Count(), 2);

		State.Clear().await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(!State.Contains("alpha"));

		assert!(!State.Contains("beta"));
	});
}

use crate::ApplicationState::{
	DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	State::FeatureState::Surface::OutputChannels::SurfaceOutputChannels as OutputChannels,
};
