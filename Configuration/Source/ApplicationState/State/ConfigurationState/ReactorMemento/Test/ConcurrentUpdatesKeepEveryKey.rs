//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Test::ConcurrentUpdatesKeepEveryKey: ConcurrentUpdatesKeepEveryKey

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
		let Handle = Handle::new();

		let mut Tasks = Vec::new();

		for Index in 0..32u32 {
			let Handle = Handle.clone();

			Tasks.push(tokio::spawn(async move {
				let Key = format!("key-{Index}");

				Handle.SetValue(Key.clone(), json!({"index": Index})).await;

				// The reply is sent after the snapshot is published, so the
				// writer immediately observes its own update.
				assert_eq!(
					Handle.GetValue(&Key),

					Some(json!({"index": Index}))
				);
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(Handle.Len(), 32);

		for Index in 0..32u32 {
			assert_eq!(
				Handle.GetValue(&format!("key-{Index}")),

				Some(json!({"index": Index})),

				"missing key-{Index}"
			);
		}

		// Concurrent removals: only the even-indexed keys are removed.
		let mut Removals = Vec::new();

		for Index in 0..32u32 {
			if Index % 2 == 0 {
				let Handle = Handle.clone();

				Removals.push(tokio::spawn(async move {
					Handle.ClearValue(&format!("key-{Index}")).await;
				}));
			}
		}

		for Task in Removals {
			Task.await.expect("remover task");
		}

		assert_eq!(Handle.Len(), 16);

		for Index in 0..32u32 {
			assert_eq!(
				Handle.GetValue(&format!("key-{Index}")).is_some(),

				Index % 2 == 1,

				"unexpected presence for key-{Index}"
			);
		}

		// Concurrent whole-map replacements are serialized: the final map is
		// exactly one of the submitted maps, never a mixture of two.
		let Handle = Handle::new();

		let mut Replacers = Vec::new();

		for Round in 0..8u32 {
			let Handle = Handle.clone();

			Replacers.push(tokio::spawn(async move {
				let Map:BBTreeMap<String, Value> = (0..4u32)
					.map(|Index| {
						(format!("round-{Round}-{Index}"), json!(Round))
					})
					.collect();

				Handle.ReplaceAll(Map).await;
			}));
		}

		for Task in Replacers {
			Task.await.expect("replacer task");
		}

		let All = Handle.GetAll();

		assert_eq!(All.len(), 4);

		let Rounds:BBTreeSet<u32> = All
			.values()
			.map(|Value| Value.as_u64().expect("round number") as u32)
			.collect();

		assert_eq!(Rounds.len(), 1, "replacement must not mix rounds");

		let Winner = *Rounds.iter().next().expect("winning round");

		for Index in 0..4u32 {
			assert_eq!(
				All.get(&format!("round-{Winner}-{Index}")),

				Some(&json!(Winner))
			);
		}
	});
}



use serde_json::{Value, json};

use super::super::Handle::Handle;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
