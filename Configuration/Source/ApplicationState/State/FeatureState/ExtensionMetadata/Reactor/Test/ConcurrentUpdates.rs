//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::ConcurrentUpdates: ConcurrentUpdates

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race both the lazy
		// actor start and each other's updates.
		let State = Handle::new();

		let mut Tasks = Vec::new();

		for Index in 0..32u32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				let Identifier = format!("publisher.ext-{Index}");

				let Merged = State
					.Merge(
						&Identifier,
						&Fields(
							json!({"index": Index, "pinned": Index % 2 == 0}),
						),
					)
					.await
					.expect("merge");

				assert_eq!(Merged.get("index"), Some(&json!(Index)));

				// The reply is sent after the snapshot is published, so the
				// writer immediately observes its own update.
				assert_eq!(State.Get(&Identifier), Some(Merged));
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.Len(), 32);

		for Index in 0..32u32 {
			assert!(State.Contains(&format!("publisher.ext-{Index}")));
		}

		// Concurrent merges into one identifier add distinct fields: the actor
		// serializes read-modify-write, so none of the fields is lost.
		let mut Tasks = Vec::new();

		for Index in 0..32u32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				let Metadata = Field(&format!("field{Index}"), json!(Index));

				State
					.Merge("publisher.shared", &Metadata)
					.await
					.expect("shared merge");
			}));
		}

		for Task in Tasks {
			Task.await.expect("shared writer task");
		}

		let Shared = State.Get("publisher.shared").expect("shared metadata");

		let SharedFields = Shared.as_object().expect("shared object");

		assert_eq!(SharedFields.len(), 32);

		for Index in 0..32u32 {
			assert_eq!(
				SharedFields.get(&format!("field{Index}")),
				Some(&json!(Index)),
				"missing field{Index}"
			);
		}

		// Concurrent removals: only the even-indexed identifiers are removed.
		let mut Removals = Vec::new();

		for Index in 0..32u32 {
			if Index % 2 == 0 {
				let State = State.clone();

				Removals.push(tokio::spawn(async move {
					assert!(
						State
							.Remove(&format!("publisher.ext-{Index}"))
							.await
							.expect("remove")
					);
				}));
			}
		}

		for Task in Removals {
			Task.await.expect("remover task");
		}

		assert_eq!(State.Len(), 17);

		for Index in 0..32u32 {
			assert_eq!(
				State.Contains(&format!("publisher.ext-{Index}")),
				Index % 2 == 1,
				"unexpected presence for publisher.ext-{Index}"
			);
		}

		assert!(State.Contains("publisher.shared"));

		// Concurrent `Clear` calls each report a disjoint removed count: the
		// sum equals the number of seeded entries and the map ends empty.
		let State = Handle::new();

		State
			.Merge("publisher.one", &Fields(json!({"a": 1})))
			.await
			.expect("seed one");

		State
			.Merge("publisher.two", &Fields(json!({"b": 2})))
			.await
			.expect("seed two");

		State
			.Merge("publisher.three", &Fields(json!({"c": 3})))
			.await
			.expect("seed three");

		let mut Clears = Vec::new();

		for _ in 0..8u32 {
			let State = State.clone();

			Clears.push(tokio::spawn(async move {
				State.Clear().await.expect("clear")
			}));
		}

		let mut Removed = 0usize;

		for Task in Clears {
			Removed += Task.await.expect("clear task");
		}

		assert_eq!(Removed, 3);

		assert!(State.IsEmpty());
	});
}

use serde_json::json;

use super::{
	super::Handle::Handle,
	Support::{Field, Fields},
};
