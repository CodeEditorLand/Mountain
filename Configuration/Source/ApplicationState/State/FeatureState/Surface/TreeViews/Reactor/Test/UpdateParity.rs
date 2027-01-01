//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Test::UpdateParity: UpdateParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TreeViews::default();

		let Handle = &State.ActiveTreeViews;

		State.AddOrUpdate("explorer".to_string(), View("explorer")).await;

		// `Update` mirrors `BBTreeMap::update`: it runs on an existing row,
		// publishes a new snapshot and reports that the row existed.
		assert!(
			State
				.Update("explorer", |Key, View| {
					assert_eq!(Key, "explorer");

					View.Title = Some("Explorer".to_string());

					View.Description = Some("Files".to_string());
				})
				.await
		);

		assert_eq!(
			State.Get("explorer").and_then(|View| View.Title),

			Some("Explorer".to_string())
		);

		assert_eq!(
			State.Get("explorer").and_then(|View| View.Description),

			Some("Files".to_string())
		);

		assert_eq!(
			Handle
				.Snapshot()
				.get("explorer")
				.and_then(|View| View.Title.clone()),

			None
		);

		// An absent id is a no-op: the closure never runs and no row appears.
		let Ran =
			std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));

		let RanInUpdate = std::sync::Arc::clone(&Ran);

		assert!(
			!State
				.Update("missing", move |_, View| {
					RanInUpdate
						.store(true, std::sync::atomic::Ordering::SeqCst);

					View.Title = Some("Created".to_string());
				})
				.await
		);

		assert!(!Ran.load(std::sync::atomic::Ordering::SeqCst));

		assert!(!State.Contains("missing"));

		assert_eq!(State.Count(), 1);

		// DTO validation still applies inside the reactor: an oversized badge
		// is refused and the previous value stays stored.
		assert!(
			State
				.Update("explorer", |_, View| {
					assert!(View.SetBadge("ok".to_string()).is_ok());

					assert!(View.SetBadge("x".repeat(2_049)).is_err());
				})
				.await
		);

		assert_eq!(
			State.Get("explorer").and_then(|View| View.Badge),

			Some("ok".to_string())
		);
	});
}

fn View(Identifier:&str) -> TreeViewStateDTO {

	TreeViewStateDTO::New(
		Identifier.to_string(),

		None,

		Some("cocoon-main".to_string()),

		false,

		false,

		false,
	)
	.expect("tree view DTO")
}

use crate::ApplicationState::{
	DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
	State::FeatureState::Surface::TreeViews::SurfaceTreeViews as TreeViews,
};
