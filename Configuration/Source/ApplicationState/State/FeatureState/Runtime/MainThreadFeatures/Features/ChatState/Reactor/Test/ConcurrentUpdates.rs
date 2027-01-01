//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Reactor::Test::ConcurrentUpdates: ConcurrentUpdates

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	// Built outside the runtime so the writers below also race the lazy actor
	// start of every registry as well as each other's writes.
	let State = ChatState::default();

	Runtime.block_on(async {
		let Registries:Vec<(&str, &Registry)> = vec![
			("Agents", &State.Agents),
			("AgentCompletionsProviders", &State.AgentCompletionsProviders),
			(
				"ParticipantDetectionProviders",

				&State.ParticipantDetectionProviders,
			),
			(
				"SessionCustomizationProviders",

				&State.SessionCustomizationProviders,
			),
			("PromptFileProviders", &State.PromptFileProviders),
			("SessionItemControllers", &State.SessionItemControllers),
			("SessionContentProviders", &State.SessionContentProviders),
			("ContextProviders", &State.ContextProviders),
			("ContextItems", &State.ContextItems),
			("DebugLogProviders", &State.DebugLogProviders),
			("DebugEvents", &State.DebugEvents),
			("OutputRenderers", &State.OutputRenderers),
			("StatusEntries", &State.StatusEntries),
			("Quotas", &State.Quotas),
			("Sessions", &State.Sessions),
			("SessionInputStates", &State.SessionInputStates),
			("Customizations", &State.Customizations),
			("PromptFiles", &State.PromptFiles),
			("Notifications", &State.Notifications),
			("CoreDebugSubscriptions", &State.CoreDebugSubscriptions),
			("ActiveChatSession", &State.ActiveChatSession),
			("CustomAgents", &State.CustomAgents),
			("Instructions", &State.Instructions),
			("Skills", &State.Skills),
			("SlashCommands", &State.SlashCommands),
			("Hooks", &State.Hooks),
			("Plugins", &State.Plugins),
			("SessionItems", &State.SessionItems),
		];

		// Concurrent inserts into every chat-state registry through cloned
		// handles must all survive.
		for (Name, Registry) in &Registries {
			let mut Tasks = Vec::new();

			for Index in 0..8 {
				let Registry = (**Registry).clone();

				Tasks.push(tokio::spawn(async move {
					Registry.Insert(format!("key{Index}"), json!(Index)).await;
				}));
			}

			for Task in Tasks {
				Task.await.expect("writer task");
			}

			assert_eq!(
				Registry.Len(),

				8,

				"{Name}: every concurrent insert must survive"
			);

			for Index in 0..8 {
				assert_eq!(
					Registry.Get(&format!("key{Index}")),

					Some(json!(Index)),

					"{Name}: inserted key must be readable"
				);
			}
		}

		// Concurrent increments through cloned handles must all land; the
		// actor serializes each read-modify-write.
		let First = &State.Agents;

		First.Insert("shared", json!(0)).await;

		let mut Increments = Vec::new();

		for _ in 0..64 {
			let First = (*First).clone();

			Increments.push(tokio::spawn(async move {
				First.Increment("shared").await
			}));
		}

		let mut Returned = Vec::new();

		for Task in Increments {
			Returned.push(Task.await.expect("increment task"));
		}

		Returned.sort_unstable();

		assert_eq!(Returned, (1..=64).collect::<Vec<u64>>());

		assert_eq!(First.Get("shared"), Some(json!(64)));

		// Concurrent closure-based updates to one object must all be applied.
		First.Insert("counter", json!({ "n":0 })).await;

		let mut Updates = Vec::new();

		for _ in 0..32 {
			let First = (*First).clone();

			Updates.push(tokio::spawn(async move {
				First
					.UpdateEntry("counter", |Object| {
						let Current = Object
							.get("n")
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0);

						Object.insert("n".to_string(), json!(Current + 1));
					})
					.await
			}));
		}

		for Task in Updates {
			assert!(Task.await.expect("update task"));
		}

		assert_eq!(First.Get("counter"), Some(json!({ "n":32 })));

		// Concurrent appends to one shared array must all survive.
		let mut Appends = Vec::new();

		for Index in 0..32 {
			let First = (*First).clone();

			Appends.push(tokio::spawn(async move {
				First.Append("log", json!(Index)).await;
			}));
		}

		for Task in Appends {
			Task.await.expect("append task");
		}

		assert_eq!(
			First.Get("log").expect("log array").as_array().map(Vec::len),

			Some(32)
		);

		assert_eq!(First.Len(), 11);

		// The last registry stayed untouched by the writes to the first.
		assert_eq!(State.SessionItems.Len(), 8);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::Registry::CoreRegistryRowType as Registry,
	Features::ChatState::FeaturesChatState as ChatState,
};

use serde_json::json;
