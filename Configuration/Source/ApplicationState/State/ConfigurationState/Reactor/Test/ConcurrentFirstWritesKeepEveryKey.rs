//! # LibraryMountain::ApplicationState::State::ConfigurationState::Reactor::Test::ConcurrentFirstWritesKeepEveryKey: ConcurrentFirstWritesKeepEveryKey

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other's read-modify-write updates.
		let State = ConfigurationState::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.SetGlobalValue(&format!("scope.key{Index}"), json!(Index))
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		let Global = State.GetGlobalConfiguration();

		let Scope = Global
			.as_object()
			.and_then(|Object| Object.get("scope"))
			.and_then(|Scope| Scope.as_object())
			.expect("scope object");

		assert_eq!(
			Scope.len(),

			32,

			"every concurrent first write must survive: {Global}"
		);

		for Index in 0..32 {
			assert_eq!(
				Scope.get(&format!("key{Index}")),

				Some(&json!(Index)),

				"missing key{Index}: {Global}"
			);
		}

		// Only the global scope was written; its independent peers never
		// started and stay empty.
		assert_eq!(State.GetWorkSpaceConfiguration(), json!({}));

		assert_eq!(State.GetMemoryConfiguration(), json!({}));
	});
}

use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState;
