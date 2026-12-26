//! # LibraryMountain::IPC::ReactorConformance::State::Tasks: task-execution reactor checks
//!
//! ## Contract
//!
//! - With `ReactorTasks`, exercises execution and definition storage, finish
//!   and bounded retention eviction, run-id allocation, provider registration
//!   and signature lookup through the real `Tasks` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.
//! - The retention check intentionally inserts `MaxRetainedExecutions + 2`
//!   finished executions to observe the oldest-ended eviction boundary.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Tasks` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorTasks")]
	{
		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::Tasks::{
				MaxRetainedExecutions::Const as MaxRetainedExecutions,
				Struct as Tasks,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Tasks";

		let Insert = "Tasks::Insert";

		let StoreTask = "Tasks::StoreTask";

		let Finish = "Tasks::Finish";

		let NextID = "Tasks::NextID";

		let RegisterProvider = "Tasks::RegisterProvider";

		let RememberSignature = "Tasks::RememberTaskSignature";

		Suite::new(
			"State::Tasks",

			Family,

			vec![
				Verify("stores-running-execution", Insert, Family, || {
					let State = Tasks::default();

					Run(async {
						State.Insert(1, json!({ "state": "running" })).await;

						assert_eq!(
							State.Get(1),

							Some(json!({ "state": "running" }))
						);

						assert_eq!(State.Get(2), None);
					});
				}),

				Verify("stores-task-definition", StoreTask, Family, || {
					let State = Tasks::default();

					Run(async {
						State.StoreTask(1, json!({ "name": "active" })).await;

						assert_eq!(
							State.GetTask(1),

							Some(json!({ "name": "active" }))
						);

						assert_eq!(State.GetTask(2), None);
					});
				}),

				Verify(
					"finish-records-ended-and-exit-code",

					Finish,

					Family,

					|| {
						let State = Tasks::default();

						Run(async {
							State
								.Insert(1, json!({ "state": "running" }))
								.await;

							State.Finish(1, Some(7)).await;

							let Ended =
								State.Get(1).expect("finished execution");

							assert_eq!(Ended["state"], json!("ended"));

							assert_eq!(Ended["exitCode"], json!(7));

							assert!(Ended.get("endedAt").is_some());
						});
					},
				),

				Verify(
					"finish-evicts-oldest-ended-beyond-retention",

					Finish,

					Family,

					|| {
						let State = Tasks::default();

						Run(async {
							// ID 1 stays active throughout; IDs 2..=258 finish.
							State
								.Insert(1, json!({ "state": "running" }))
								.await;

							State
								.StoreTask(1, json!({ "name": "active" }))
								.await;

							let Last = MaxRetainedExecutions as u64 + 2;

							for ID in 2..=Last {
								State
									.Insert(ID, json!({ "state": "running" }))
									.await;

								State
									.StoreTask(
										ID,

										json!({ "name": format!("task-{ID}") }),
									)
									.await;
							}

							for ID in 2..=Last {
								State.Finish(ID, Some(ID as i64)).await;
							}

							// The oldest ended execution and its definition are
							// evicted; newer ended ones and the active entry
							// remain.
							assert_eq!(State.Get(2), None);

							assert_eq!(State.GetTask(2), None);

							assert!(State.Get(3).is_some());

							assert!(State.GetTask(3).is_some());

							let Ended =
								State.Get(Last).expect("newest ended retained");

							assert_eq!(Ended["state"], json!("ended"));

							assert_eq!(Ended["exitCode"], json!(Last as i64));

							assert!(State.GetTask(Last).is_some());

							assert_eq!(
								State.Get(1),

								Some(json!({ "state": "running" }))
							);

							assert_eq!(
								State.GetTask(1),

								Some(json!({ "name": "active" }))
							);

							State.Finish(Last + 1, None).await;

							assert_eq!(State.Get(3), None);

							assert_eq!(State.GetTask(3), None);

							assert!(State.Get(Last + 1).is_some());

							assert_eq!(
								State.Get(1),

								Some(json!({ "state": "running" }))
							);

							assert_eq!(
								State.GetTask(1),

								Some(json!({ "name": "active" }))
							);
						});
					},
				),

				Verify("next-id-starts-at-one", NextID, Family, || {
					let State = Tasks::default();

					Run(async {
						assert_eq!(State.NextID().await, 1);

						assert_eq!(State.NextID().await, 2);

						assert_eq!(State.NextID().await, 3);
					});
				}),

				Verify(
					"providers-list-in-handle-order-and-unregister",

					RegisterProvider,

					Family,

					|| {
						let State = Tasks::default();

						Run(async {
							assert!(State.Providers().is_empty());

							assert!(!State.HasProviders());

							State.RegisterProvider(5, "npm").await;

							State.RegisterProvider(2, "shell").await;

							State.RegisterProvider(9, "npm").await;

							assert!(State.HasProviders());

							assert_eq!(
								State.Providers(),

								vec![
									json!({ "handle": 2, "type": "shell" }),

									json!({ "handle": 5, "type": "npm" }),

									json!({ "handle": 9, "type": "npm" }),
								]
							);

							// The first matching provider in ascending handle
							// order wins.
							assert_eq!(
								State.ProviderHandleForType("npm"),

								Some(5)
							);

							assert_eq!(
								State.ProviderHandleForType("shell"),

								Some(2)
							);

							assert_eq!(
								State.ProviderHandleForType("missing"),

								None
							);

							// Registering an existing handle replaces its type.
							State.RegisterProvider(2, "process").await;

							assert_eq!(
								State.ProviderHandleForType("shell"),

								None
							);

							assert_eq!(
								State.ProviderHandleForType("process"),

								Some(2)
							);

							State.UnregisterProvider(5).await;

							assert_eq!(
								State.ProviderHandleForType("npm"),

								Some(9)
							);

							State.UnregisterProvider(404).await;

							assert_eq!(State.Providers().len(), 2);

							State.UnregisterProvider(2).await;

							State.UnregisterProvider(9).await;

							assert!(State.Providers().is_empty());

							assert!(!State.HasProviders());
						});
					},
				),

				Verify(
					"signatures-resolve-and-overwrite",

					RememberSignature,

					Family,

					|| {
						let State = Tasks::default();

						Run(async {
							assert_eq!(
								State.TaskIDForSignature("missing"),

								None
							);

							State
								.RememberTaskSignature("alpha".to_string(), 10)
								.await;

							State
								.RememberTaskSignature("beta".to_string(), 11)
								.await;

							assert_eq!(
								State.TaskIDForSignature("alpha"),

								Some(10)
							);

							assert_eq!(
								State.TaskIDForSignature("beta"),

								Some(11)
							);

							State
								.RememberTaskSignature("alpha".to_string(), 12)
								.await;

							assert_eq!(
								State.TaskIDForSignature("alpha"),

								Some(12)
							);

							assert_eq!(
								State.TaskIDForSignature("beta"),

								Some(11)
							);

							assert_eq!(
								State.TaskIDForSignature("missing"),

								None
							);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorTasks"))]
	{
		Unsupported("State::Tasks", "Tasks", "ReactorTasks")
	}
}
