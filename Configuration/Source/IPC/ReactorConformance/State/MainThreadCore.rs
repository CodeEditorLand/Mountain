//! # LibraryMountain::IPC::ReactorConformance::State::MainThreadCore: reusable MainThread registry and counter reactor checks
//!
//! ## Contract
//!
//! - With `ReactorMainThread`, exercises the reusable `Core::Registry::CoreRegistryRowType`
//!   handle (backed by `RegistryReactor`/`Handle`) and the reusable
//!   `Core::IDCounter::CoreIDCounterRow` handle (backed by `IDCounterReactor`/handle)
//!   directly: full CRUD vocabulary, snapshot immutability and shared-entry
//!   `Arc` reuse, cloned-handle sharing, concurrent writers, detached bridge
//!   ordering and counter minting.
//! - Without `ReactorMainThread`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   mutex/atomic implementation is not compared in process.
//! - The detached bridge is covered for insert, append, update-entry and
//!   remove; the remaining detached variants share the same enqueue path.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `MainThreadCore` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorMainThread")]
	{
		use std::sync::Arc;

		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::{
				IDCounter::CoreIDCounterRow as IDCounter,
				Registry::CoreRegistryRowType as Registry,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::{
			Check::Fn as Verify,
			MainThreadSupport::{Concurrent, ConcurrentCounter, Vocabulary},
		};

		let Family = "MainThreadCore";

		let Registry_Endpoint = "MainThreadCore::Registry";

		let Counter_Endpoint = "MainThreadCore::IDCounter";

		Suite::new(
			"State::MainThreadCore",

			Family,

			vec![
				Verify(
					"registry-full-crud-vocabulary",

					Registry_Endpoint,

					Family,

					|| {
						let State = Registry::default();

						Run(async move {
							Vocabulary(&State, "MainThreadCore.Registry").await;
						});
					},
				),

				Verify(
					"snapshot-reads-reflect-writes-and-stay-immutable",

					Registry_Endpoint,

					Family,

					|| {
						let State = Registry::default();

						Run(async move {
							State.Insert("keep", json!({ "value":1 })).await;

							State.Insert("change", json!({ "value":1 })).await;

							let Before = State.Snapshot();

							assert_eq!(Before.len(), 2, "seed snapshot length");

							assert!(
								State
									.UpdateEntry("change", |Object| {
										Object.insert(
											"value".to_string(),

											json!(2),
										);
									})
									.await,

								"update entry must apply"
							);

							assert_eq!(
								State.Get("change"),

								Some(json!({ "value":2 })),

								"snapshot reads must reflect the completed write"
							);

							let After = State.Snapshot();

							assert_eq!(
								After
									.get("change")
									.map(|Entry| (**Entry).clone()),

								Some(json!({ "value":2 })),

								"new snapshot carries the write"
							);

							assert_eq!(
								Before
									.get("change")
									.map(|Entry| (**Entry).clone()),

								Some(json!({ "value":1 })),

								"old snapshot must stay immutable"
							);

							let Before_Keep =
								Before.get("keep").expect("keep before");

							let After_Keep =
								After.get("keep").expect("keep after");

							assert!(
								Arc::ptr_eq(Before_Keep, After_Keep),

								"untouched entries must be shared across snapshots"
							);

							assert!(
								!Arc::ptr_eq(
									Before
										.get("change")
										.expect("change before"),

									After.get("change").expect("change after"),
								),

								"touched entries must be fresh Arcs"
							);

							assert_eq!(State.Read(|Map| Map.len()), 2);

							assert_eq!(State.Len(), 2);

							assert!(State.Contains("keep"));

							assert!(State.Contains("change"));

							assert_eq!(
								State.Remove("change").await,

								Some(json!({ "value":2 })),

								"remove returns the removed value"
							);

							assert_eq!(State.Get("change"), None);

							assert_eq!(State.Len(), 1);

							assert_eq!(
								After.len(),

								2,

								"old snapshot keeps removed entry"
							);

							State.Clear().await;

							assert!(
								State.IsEmpty(),

								"clear empties the latest snapshot"
							);

							assert_eq!(
								After.len(),

								2,

								"old snapshot keeps cleared entries"
							);

							assert_eq!(
								Before.len(),

								2,

								"oldest snapshot stays intact"
							);
						});
					},
				),

				Verify(
					"cloned-handles-share-actor-and-snapshot",

					Registry_Endpoint,

					Family,

					|| {
						let State = Registry::default();

						Run(async move {
							let Clone = State.clone();

							assert!(
								Arc::ptr_eq(
									&Clone.Snapshot(),

									&State.Snapshot()
								),

								"clones must share the latest snapshot Arc"
							);

							Clone
								.Insert("shared", json!({ "handle":"clone" }))
								.await;

							assert_eq!(
								State.Get("shared"),

								Some(json!({ "handle":"clone" })),

								"clone write must be visible through the original handle"
							);

							assert_eq!(State.Len(), 1);

							assert_eq!(Clone.Len(), 1);

							assert!(
								Arc::ptr_eq(
									&Clone.Snapshot(),

									&State.Snapshot()
								),

								"clones keep sharing the published snapshot"
							);
						});
					},
				),

				Verify(
					"concurrent-writers-retain-every-update",

					Registry_Endpoint,

					Family,

					|| {
						let State = Registry::default();

						Run(async move {
							Concurrent(&State, "MainThreadCore.Registry").await;
						});
					},
				),

				Verify(
					"detached-writes-apply-in-call-order",

					Registry_Endpoint,

					Family,

					|| {
						Run(async {
							let State = Registry::default();

							State.InsertDetached("key", json!(1));

							State.InsertDetached("key", json!(2));

							State.AppendDetached("list", json!("a"));

							State.AppendDetached("list", json!("b"));

							State.InsertDetached("object", json!({}));

							State.UpdateEntryDetached(
								"object",

								move |Object| {
									Object.insert(
										"flag".to_string(),

										json!(true),
									);
								},
							);

							State.RemoveDetached("key");

							// An awaited command enters the same FIFO actor
							// mailbox after every detached command, so its
							// reply is a deterministic barrier instead of a
							// timing spin under the shared conformance runtime.
							State.Insert("barrier", json!(true)).await;

							assert_eq!(
								State.Get("barrier"),

								Some(json!(true)),

								"barrier write must apply"
							);

							assert_eq!(
								State.Get("key"),

								None,

								"detached remove must be applied after detached inserts"
							);

							assert_eq!(
								State.Get("list"),

								Some(json!(["a", "b"])),

								"detached appends must apply in call order"
							);

							assert_eq!(
								State.Get("object"),

								Some(json!({ "flag":true })),

								"detached UpdateEntry must be applied"
							);
						});
					},
				),

				Verify(
					"counter-mints-from-configured-start-and-default-zero",

					Counter_Endpoint,

					Family,

					|| {
						Run(async {
							let Counter = IDCounter::new(1);

							assert_eq!(Counter.Peek(), 1, "configured start");

							assert_eq!(Counter.Next().await, 1, "first mint");

							assert_eq!(
								Counter.Peek(),

								2,

								"peek after first mint"
							);

							assert_eq!(Counter.Next().await, 2, "second mint");

							assert_eq!(
								Counter.Peek(),

								3,

								"peek after second mint"
							);

							let Zero = IDCounter::default();

							assert_eq!(
								Zero.Peek(),

								0,

								"default counter starts at zero"
							);

							assert_eq!(
								Zero.Next().await,

								0,

								"default first mint"
							);

							assert_eq!(
								Zero.Peek(),

								1,

								"default peek after mint"
							);
						});
					},
				),

				Verify(
					"concurrent-counter-mints-are-unique-and-contiguous",

					Counter_Endpoint,

					Family,

					|| {
						Run(async {
							let Counter = IDCounter::new(1);

							ConcurrentCounter(
								&Counter,

								"MainThreadCore.IDCounter",
							)
							.await;
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorMainThread"))]
	{
		Unsupported(
			"State::MainThreadCore",

			"MainThreadCore",

			"ReactorMainThread",
		)
	}
}
