//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Test::CrudAndVisibilityParity: CrudAndVisibilityParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TreeViews::default();

		for Identifier in ["alpha", "beta", "gamma"] {
			State
				.AddOrUpdate(
					Identifier.to_string(),

					View(Identifier, Some(Identifier)),
				)
				.await;
		}

		assert_eq!(State.Count(), 3);

		assert!(State.Contains("alpha"));

		assert!(State.Contains("beta"));

		assert!(State.Contains("gamma"));

		assert!(!State.Contains("missing"));

		assert_eq!(
			State.Get("beta").and_then(|View| View.Title),

			Some("beta".to_string())
		);

		assert!(State.Get("missing").is_none());

		let All = State.GetAll();

		assert_eq!(All.len(), 3);

		for Identifier in ["alpha", "beta", "gamma"] {
			assert_eq!(
				All.get(Identifier).and_then(|View| View.Title.clone()),

				Some(Identifier.to_string())
			);
		}

		// `GetAll` hands out detached clones: mutating one must not touch
		// state.
		let mut Detached = State.GetAll();

		if let Some(View) = Detached.get_mut("alpha") {
			View.Title = Some("mutated".to_string());
		}

		assert_eq!(
			State.Get("alpha").and_then(|View| View.Title),

			Some("alpha".to_string())
		);

		// AddOrUpdate replaces the whole row.
		State
			.AddOrUpdate("beta".to_string(), View("beta", Some("Beta Renamed")))
			.await;

		assert_eq!(
			State.Get("beta").and_then(|View| View.Title),

			Some("Beta Renamed".to_string())
		);

		assert_eq!(State.Count(), 3);

		// SetVisible flips an existing row and never creates a missing one.
		State.SetVisible("beta", true).await;

		assert_eq!(State.Get("beta").map(|View| View.IsVisible), Some(true));

		State.SetVisible("beta", false).await;

		assert_eq!(State.Get("beta").map(|View| View.IsVisible), Some(false));

		State.SetVisible("missing", true).await;

		assert!(!State.Contains("missing"));

		assert_eq!(State.Count(), 3);

		// Removing an absent id is a no-op; removing an existing one drops it.
		State.Remove("missing").await;

		assert_eq!(State.Count(), 3);

		State.Remove("beta").await;

		assert_eq!(State.Count(), 2);

		assert!(!State.Contains("beta"));

		assert_eq!(State.GetAll().len(), 2);

		assert!(State.Get("beta").is_none());

		// Clones share the latest snapshot, the actor and the write gate.
		let Clone = State.clone();

		State
			.AddOrUpdate("delta".to_string(), View("delta", Some("Delta")))
			.await;

		assert_eq!(Clone.Count(), 3);

		assert_eq!(
			Clone.Get("delta").and_then(|View| View.Title),

			Some("Delta".to_string())
		);

		Clone.SetVisible("delta", true).await;

		assert_eq!(State.Get("delta").map(|View| View.IsVisible), Some(true));

		Clone.Remove("gamma").await;

		assert!(!State.Contains("gamma"));

		assert_eq!(State.Count(), 2);

		// Clear drops every remaining row.
		State.Clear().await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(!Clone.Contains("alpha"));

		assert!(!Clone.Contains("delta"));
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
