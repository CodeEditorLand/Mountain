//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TreeViews::default();

		let Handle = &State.ActiveTreeViews;

		// First async write lazily starts the actor; the snapshot reads below
		// observe the published table.
		State
			.AddOrUpdate(
				"explorer".to_string(),

				View("explorer", Some("Files")),
			)
			.await;

		assert_eq!(State.Count(), 1);

		assert_eq!(
			State.Get("explorer").and_then(|View| View.Title),

			Some("Files".to_string())
		);

		// Updating replaces the stored view in the next snapshot while an
		// already-taken snapshot stays immutable.
		let BeforeUpdate = Handle.Snapshot();

		State
			.AddOrUpdate(
				"explorer".to_string(),

				View("explorer", Some("Explorer")),
			)
			.await;

		assert_eq!(
			BeforeUpdate.get("explorer").and_then(|View| View.Title.clone()),

			Some("Files".to_string())
		);

		assert_eq!(
			State.Get("explorer").and_then(|View| View.Title),

			Some("Explorer".to_string())
		);

		// Removing drops the row from the latest snapshot.
		State.Remove("explorer").await;

		assert_eq!(State.Count(), 0);

		assert!(!State.Contains("explorer"));

		assert!(State.Get("explorer").is_none());

		assert!(State.GetAll().is_empty());

		// Clearing drops every remaining row.
		State
			.AddOrUpdate("alpha".to_string(), View("alpha", Some("Alpha")))
			.await;

		State.AddOrUpdate("beta".to_string(), View("beta", Some("Beta"))).await;

		assert_eq!(State.Count(), 2);

		State.Clear().await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(!State.Contains("alpha"));

		assert!(!State.Contains("beta"));
	});
}

fn View(Identifier:&str, Title:Option<&str>) -> TreeViewStateDTO {

	let mut View = TreeViewStateDTO::New(
		Identifier.to_string(),

		None,

		Some("cocoon-main".to_string()),

		false,

		false,

		false,
	)
	.expect("tree view DTO");

	View.Title = Title.map(str::to_string);

	View
}

use crate::ApplicationState::{
	DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
	State::FeatureState::Surface::TreeViews::SurfaceTreeViews as TreeViews,
};
