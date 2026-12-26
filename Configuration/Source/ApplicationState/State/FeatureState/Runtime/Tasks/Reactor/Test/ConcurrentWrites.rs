//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::Test::ConcurrentWrites: ConcurrentWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other's typed commands.
		let State = Tasks::default();

		let mut Writers = Vec::new();

		for Index in 0..32u64 {
			let State = State.clone();

			Writers.push(tokio::spawn(async move {
				let ID = State.NextID().await;

				State
					.Insert(ID, json!({ "index": Index, "state": "running" }))
					.await;

				State
					.StoreTask(ID, json!({ "name": format!("task-{Index}") }))
					.await;

				State
					.RegisterProvider(Index as u32, &format!("type-{Index}"))
					.await;

				State
					.RememberTaskSignature(format!("sig-{Index:02}"), ID)
					.await;

				ID
			}));
		}

		let mut IDs = Vec::new();

		for Writer in Writers {
			IDs.push(Writer.await.expect("writer task"));
		}

		let mut Sorted = IDs.clone();

		Sorted.sort_unstable();

		assert_eq!(Sorted, (1..=32).collect::<Vec<u64>>());

		assert_eq!(State.Providers().len(), 32);

		for Index in 0..32u64 {
			let ID = IDs[Index as usize];

			let Entry = State.Get(ID).expect("execution");

			assert_eq!(Entry["index"], json!(Index));

			assert_eq!(Entry["state"], json!("running"));

			assert_eq!(
				State.GetTask(ID),

				Some(json!({ "name": format!("task-{Index}") }))
			);

			assert_eq!(
				State.TaskIDForSignature(&format!("sig-{Index:02}")),

				Some(ID)
			);

			assert_eq!(
				State.ProviderHandleForType(&format!("type-{Index}")),

				Some(Index as u32)
			);
		}

		// Concurrent finishes all end their own entries and keep them readable.
		let mut Finishers = Vec::new();

		for Index in 0..32u64 {
			let State = State.clone();

			let ID = IDs[Index as usize];

			Finishers.push(tokio::spawn(async move {
				State.Finish(ID, Some(Index as i64)).await;
			}));
		}

		for Finisher in Finishers {
			Finisher.await.expect("finisher task");
		}

		for Index in 0..32u64 {
			let ID = IDs[Index as usize];

			let Entry = State.Get(ID).expect("ended execution");

			assert_eq!(Entry["state"], json!("ended"));

			assert_eq!(Entry["exitCode"], json!(Index as i64));
		}
	});
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct as Tasks;
