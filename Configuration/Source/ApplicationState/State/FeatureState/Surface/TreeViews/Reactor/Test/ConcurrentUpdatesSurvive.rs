//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Test::ConcurrentUpdatesSurvive: ConcurrentUpdatesSurvive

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
		let State = TreeViews::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.AddOrUpdate(
						format!("view{Index}"),

						View(&format!("view{Index}")),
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
				State
					.Get(&format!("view{Index}"))
					.expect("tree view")
					.ViewIdentifier,

				format!("view{Index}")
			);
		}

		// Concurrent closure updates to one shared row through cloned handles
		// must all land; the write gate and actor serialize them.
		State.AddOrUpdate("shared".to_string(), View("shared")).await;

		let mut Updates = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Updates.push(tokio::spawn(async move {
				assert!(
					State
						.Update("shared", move |_, View| {
							let _ = View
								.CheckboxStates
								.insert(format!("item{Index}"), true);
						})
						.await
				);
			}));
		}

		for Task in Updates {
			Task.await.expect("update task");
		}

		assert_eq!(State.Count(), 33);

		let Shared = State.Get("shared").expect("shared tree view");

		for Index in 0..32 {
			assert_eq!(
				Shared
					.CheckboxStates
					.read(&format!("item{Index}"), |_, Value| *Value),

				Some(true),

				"every concurrent update must survive"
			);
		}

		for Index in 0..32 {
			assert_eq!(
				State
					.Get(&format!("view{Index}"))
					.expect("tree view")
					.ViewIdentifier,

				format!("view{Index}")
			);
		}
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
