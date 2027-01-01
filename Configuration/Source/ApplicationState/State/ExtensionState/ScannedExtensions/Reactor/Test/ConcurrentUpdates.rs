//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Reactor::Test::ConcurrentUpdates: ConcurrentUpdates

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
		let State = ScannedExtensions::default();

		let mut Tasks = Vec::new();

		for Index in 0..32u32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				let Identifier = format!("acme.ext-{Index}");

				State
					.AddOrUpdate(
						Identifier.clone(),

						Extension(&Identifier, &format!("Extension {Index}")),
					)
					.await;

				// The reply is sent after the snapshot is published, so the
				// writer immediately observes its own update.
				assert_eq!(
					State.Get(&Identifier).map(|Extension| Extension.Name),

					Some(format!("Extension {Index}"))
				);
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.Count(), 32);

		let All = State.GetAll();

		assert_eq!(All.len(), 32);

		for Index in 0..32u32 {
			let Identifier = format!("acme.ext-{Index}");

			assert_eq!(
				All.get(&Identifier).map(|Extension| Extension.Name.clone()),

				Some(format!("Extension {Index}")),

				"missing {Identifier}"
			);
		}

		// Concurrent removals: only the even-indexed identifiers are removed.
		let mut Removals = Vec::new();

		for Index in 0..32u32 {
			if Index % 2 == 0 {
				let State = State.clone();

				Removals.push(tokio::spawn(async move {
					State.Remove(&format!("acme.ext-{Index}")).await;
				}));
			}
		}

		for Task in Removals {
			Task.await.expect("remover task");
		}

		assert_eq!(State.Count(), 16);

		for Index in 0..32u32 {
			assert_eq!(
				State.Contains(&format!("acme.ext-{Index}")),

				Index % 2 == 1,

				"unexpected presence for acme.ext-{Index}"
			);
		}

		// Concurrent updates to one identifier are serialized by the actor:
		// the final value is one complete description, never a torn mix.
		let mut Replacements = Vec::new();

		for Index in 0..16u32 {
			let State = State.clone();

			Replacements.push(tokio::spawn(async move {
				State
					.AddOrUpdate(
						"acme.shared".to_string(),

						Extension("acme.shared", &format!("Shared {Index}")),
					)
					.await;
			}));
		}

		for Task in Replacements {
			Task.await.expect("replacement task");
		}

		let Shared = State.Get("acme.shared").expect("shared extension");

		assert!(
			(0..16).any(|Index| Shared.Name == format!("Shared {Index}")),

			"unexpected shared name {}",

			Shared.Name
		);

		// Two concurrent `SetAll` replacements serialize: the final table is
		// exactly one replacement, never a merge of both.
		let StateA = State.clone();

		let StateB = State.clone();

		let First = tokio::spawn(async move {
			let mut Map = BBTreeMap::new();

			Map.insert(
				"acme.only-a".to_string(),

				Extension("acme.only-a", "Only A"),
			);

			StateA.SetAll(Map).await;
		});

		let Second = tokio::spawn(async move {
			let mut Map = BBTreeMap::new();

			Map.insert(
				"acme.only-b".to_string(),

				Extension("acme.only-b", "Only B"),
			);

			StateB.SetAll(Map).await;
		});

		First.await.expect("set-all task a");

		Second.await.expect("set-all task b");

		let mut FinalKeys:Vec<String> = State.GetAll().into_keys().collect();

		FinalKeys.sort();

		assert!(
			FinalKeys == vec!["acme.only-a".to_string()]
				|| FinalKeys == vec!["acme.only-b".to_string()],

			"SetAll results merged: {FinalKeys:?}"
		);

		assert_eq!(State.Count(), 1);
	});
}

use serde_json::json;

use crate::ApplicationState::{
	DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow as ScannedExtensions,
};

fn Extension(Identifier:&str, Name:&str) -> ExtensionDescriptionStateDTO {

	ExtensionDescriptionStateDTO::CreateMinimal(
		json!({ "value": Identifier }),

		Name.to_string(),

		"1.0.0".to_string(),

		"acme".to_string(),
	)
	.expect("minimal extension")
}

use bbtree::unsync::BBTreeMap;
