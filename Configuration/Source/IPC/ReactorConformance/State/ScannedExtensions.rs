//! # LibraryMountain::IPC::ReactorConformance::State::ScannedExtensions: scanned-extensions reactor checks
//!
//! ## Contract
//!
//! - With `ReactorExtensionState`, exercises the real `ScannedExtensions`
//!   handle: default reads, `AddOrUpdate` insert/replace and ordered reads,
//!   `Remove`, `Clear`, `SetAll` whole-table replacement, immutable
//!   copy-on-write snapshots with shared unchanged entries, clone sharing,
//!   concurrent unique writes and instance independence, all on the shared
//!   conformance runtime.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   non-reactor path is compiled out under this feature and is not compared in
//!   process.
//! - Each check uses a fresh `ScannedExtensions` handle and check-specific
//!   identifiers; no process-global table is shared.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `ScannedExtensions` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorExtensionState")]
	{
		use std::{ops::ControlFlow, sync::Arc};

		use serde_json::json;

		use crate::{
			ApplicationState::{
				DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
				State::ExtensionState::ScannedExtensions::{
					Reactor::Handle::Handle as ScannedHandle,
					ExtensionStateScannedExtensionsRow as ScannedExtensions,
				},
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "ScannedExtensions";

		let Read = "ScannedExtensions::Read";

		let AddOrUpdate = "ScannedExtensions::AddOrUpdate";

		let Remove = "ScannedExtensions::Remove";

		let Clear = "ScannedExtensions::Clear";

		let SetAll = "ScannedExtensions::SetAll";

		let Snapshot = "ScannedExtensions::Snapshot";

		let Extension = |Identifier:&str, Name:&str| {
			ExtensionDescriptionStateDTO::CreateMinimal(
				json!({ "value": Identifier }),

				Name.to_string(),

				"1.0.0".to_string(),

				"acme".to_string(),
			)
			.expect("minimal extension")
		};

		Suite::new(
			"State::ScannedExtensions",

			Family,

			vec![
				Verify(
					"default-is-empty-and-reads-are-side-effect-free",

					Read,

					Family,

					|| {
						let State = ScannedExtensions::default();

						assert_eq!(State.Count(), 0);

						assert!(State.GetAll().is_empty());

						assert!(State.Get("scanned.default.missing").is_none());

						assert!(!State.Contains("scanned.default.missing"));

						assert!(State.ScannedExtensions.is_empty());

						assert_eq!(State.ScannedExtensions.len(), 0);

						assert!(
							State.ScannedExtensions.Read(|Map| Map.is_empty())
						);

						assert!(State.ScannedExtensions.Snapshot().is_empty());

						assert_eq!(
							State
								.ScannedExtensions
								.read("scanned.default.missing", |_, _| ()),

							None
						);

						assert_eq!(
							State
								.ScannedExtensions
								.scan::<String, ()>(.., |_, _| {
									ControlFlow::Continue(())
								}),

							None
						);

						assert_eq!(
							State
								.ScannedExtensions
								.range_cloned::<String, _>(..)
								.count(),

							0
						);

						assert!(
							!State
								.ScannedExtensions
								.contains_key("scanned.default.missing")
						);

						// A constructed handle is also empty outside a Tokio
						// runtime; the actor starts lazily on the first write.
						let Constructed = ScannedHandle::new();

						assert!(Constructed.is_empty());

						assert_eq!(Constructed.len(), 0);
					},
				),

				Verify(
					"add-update-and-ordered-reads",

					AddOrUpdate,

					Family,

					|| {
						let State = ScannedExtensions::default();

						Run(async {
							State
								.AddOrUpdate(
									"scanned.order.b".to_string(),

									Extension("scanned.order.b", "Bee"),
								)
								.await;

							State
								.AddOrUpdate(
									"scanned.order.a".to_string(),

									Extension("scanned.order.a", "Aye"),
								)
								.await;

							State
								.AddOrUpdate(
									"scanned.order.c".to_string(),

									Extension("scanned.order.c", "Cee"),
								)
								.await;

							assert_eq!(State.Count(), 3);

							assert!(State.Contains("scanned.order.a"));

							assert!(State.Contains("scanned.order.b"));

							assert!(State.Contains("scanned.order.c"));

							assert!(!State.Contains("scanned.order.missing"));

							assert_eq!(
								State
									.Get("scanned.order.a")
									.map(|Extension| Extension.Name),

								Some("Aye".to_string())
							);

							assert!(
								State.Get("scanned.order.missing").is_none()
							);

							assert_eq!(State.GetAll().len(), 3);

							// `GetAll` and `Get` hand out detached clones.
							let mut Mutated = State
								.Get("scanned.order.a")
								.expect("stored extension");

							Mutated.Name = "Mutated".to_string();

							assert_eq!(
								State
									.Get("scanned.order.a")
									.map(|Extension| Extension.Name),

								Some("Aye".to_string())
							);

							// The read facade yields identifiers in ascending
							// order.
							let Keys:Vec<String> = State
								.ScannedExtensions
								.range_cloned::<String, _>(..)
								.map(|(Identifier, _)| Identifier)
								.collect();

							assert_eq!(
								Keys,

								vec![
									"scanned.order.a".to_string(),

									"scanned.order.b".to_string(),

									"scanned.order.c".to_string()
								]
							);

							assert_eq!(
								State.ScannedExtensions.read(
									"scanned.order.b",

									|Identifier, Extension| {
										(
											Identifier.clone(),

											Extension.Name.clone(),
										)
									}
								),

								Some((
									"scanned.order.b".to_string(),

									"Bee".to_string()
								))
							);

							assert_eq!(
								State
									.ScannedExtensions
									.read("scanned.order.missing", |_, _| ()),

								None
							);

							let mut Visited:Vec<String> = Vec::new();

							let Broke = State
								.ScannedExtensions
								.scan::<String, String>(.., |Identifier, _| {
									Visited.push(Identifier.clone());

									if Identifier == "scanned.order.b" {
										return ControlFlow::Break(
											"stopped".to_string(),
										);
									}

									ControlFlow::Continue(())
								});

							assert_eq!(Broke, Some("stopped".to_string()));

							assert_eq!(
								Visited,

								vec![
									"scanned.order.a".to_string(),

									"scanned.order.b".to_string()
								]
							);

							assert_eq!(
								State
									.ScannedExtensions
									.scan::<String, ()>(.., |_, _| {
										ControlFlow::Continue(())
									}),

								None
							);

							// Replacing an existing identifier updates in place
							// without adding a key.
							State
								.AddOrUpdate(
									"scanned.order.a".to_string(),

									Extension("scanned.order.a", "Updated"),
								)
								.await;

							assert_eq!(State.Count(), 3);

							assert_eq!(
								State
									.Get("scanned.order.a")
									.map(|Extension| Extension.Name),

								Some("Updated".to_string())
							);

							assert_eq!(State.ScannedExtensions.len(), 3);

							assert!(
								State
									.ScannedExtensions
									.contains_key("scanned.order.c")
							);
						});
					},
				),

				Verify("remove-drops-only-target", Remove, Family, || {
					let State = ScannedExtensions::default();

					Run(async {
						State
							.AddOrUpdate(
								"scanned.remove.a".to_string(),

								Extension("scanned.remove.a", "Aye"),
							)
							.await;

						State
							.AddOrUpdate(
								"scanned.remove.b".to_string(),

								Extension("scanned.remove.b", "Bee"),
							)
							.await;

						State.Remove("scanned.remove.missing").await;

						assert_eq!(State.Count(), 2);

						assert!(State.Contains("scanned.remove.a"));

						State.Remove("scanned.remove.b").await;

						assert_eq!(State.Count(), 1);

						assert!(!State.Contains("scanned.remove.b"));

						assert!(State.Get("scanned.remove.b").is_none());

						assert!(State.Contains("scanned.remove.a"));

						// Removing the same absent identifier again is a
						// no-op.
						State.Remove("scanned.remove.b").await;

						assert_eq!(State.Count(), 1);

						State.Remove("scanned.remove.a").await;

						assert_eq!(State.Count(), 0);

						assert!(State.GetAll().is_empty());

						assert!(State.ScannedExtensions.is_empty());
					});
				}),

				Verify("clear-drops-every-entry", Clear, Family, || {
					let State = ScannedExtensions::default();

					Run(async {
						// Clearing an empty table is a no-op.
						State.Clear().await;

						assert_eq!(State.Count(), 0);

						for Identifier in [
							"scanned.clear.a",
							"scanned.clear.b",
							"scanned.clear.c",
						] {
							State
								.AddOrUpdate(
									Identifier.to_string(),

									Extension(Identifier, Identifier),
								)
								.await;
						}

						assert_eq!(State.Count(), 3);

						State.Clear().await;

						assert_eq!(State.Count(), 0);

						assert!(State.GetAll().is_empty());

						assert!(State.ScannedExtensions.is_empty());

						for Identifier in [
							"scanned.clear.a",
							"scanned.clear.b",
							"scanned.clear.c",
						] {
							assert!(!State.Contains(Identifier));

							assert!(State.Get(Identifier).is_none());
						}

						// The table is reusable after clear.
						State
							.AddOrUpdate(
								"scanned.clear.after".to_string(),

								Extension("scanned.clear.after", "After"),
							)
							.await;

						assert_eq!(State.Count(), 1);

						assert_eq!(
							State
								.Get("scanned.clear.after")
								.map(|Extension| Extension.Name),

							Some("After".to_string())
						);
					});
				}),

				Verify("set-all-replaces-whole-table", SetAll, Family, || {
					let State = ScannedExtensions::default();

					Run(async {
						State
							.AddOrUpdate(
								"scanned.setall.old".to_string(),

								Extension("scanned.setall.old", "Old"),
							)
							.await;

						let mut Replacement:BBTreeMap<
							String,
							ExtensionDescriptionStateDTO,
						> = BBTreeMap::new();

						Replacement.insert(
							"scanned.setall.z".to_string(),

							Extension("scanned.setall.z", "Zee"),
						);

						Replacement.insert(
							"scanned.setall.x".to_string(),

							Extension("scanned.setall.x", "Ex"),
						);

						Replacement.insert(
							"scanned.setall.y".to_string(),

							Extension("scanned.setall.y", "Why"),
						);

						State.SetAll(Replacement).await;

						assert_eq!(State.Count(), 3);

						assert!(!State.Contains("scanned.setall.old"));

						assert!(State.Get("scanned.setall.old").is_none());

						for (Identifier, Name) in [
							("scanned.setall.x", "Ex"),
							("scanned.setall.y", "Why"),
							("scanned.setall.z", "Zee"),
						] {
							assert!(State.Contains(Identifier));

							assert_eq!(
								State
									.Get(Identifier)
									.map(|Extension| Extension.Name),

								Some(Name.to_string())
							);
						}

						let Keys:Vec<String> = State
							.ScannedExtensions
							.range_cloned::<String, _>(..)
							.map(|(Identifier, _)| Identifier)
							.collect();

						assert_eq!(
							Keys,

							vec![
								"scanned.setall.x".to_string(),

								"scanned.setall.y".to_string(),

								"scanned.setall.z".to_string()
							]
						);

						// An empty replacement clears the table in one
						// published snapshot.
						let Before_Empty = State.ScannedExtensions.Snapshot();

						State.SetAll(BBTreeMap::new()).await;

						let After_Empty = State.ScannedExtensions.Snapshot();

						assert_eq!(State.Count(), 0);

						assert!(State.GetAll().is_empty());

						assert!(!Arc::ptr_eq(&Before_Empty, &After_Empty));

						assert_eq!(Before_Empty.len(), 3);

						assert!(After_Empty.is_empty());
					});
				}),

				Verify(
					"snapshots-are-immutable-copy-on-write",

					Snapshot,

					Family,

					|| {
						let State = ScannedExtensions::default();

						let Handle = State.ScannedExtensions.clone();

						Run(async {
							let Empty = Handle.Snapshot();

							assert!(Empty.is_empty());

							State
								.AddOrUpdate(
									"scanned.snapshot.a".to_string(),

									Extension("scanned.snapshot.a", "Aye"),
								)
								.await;

							let After_A = Handle.Snapshot();

							assert!(!Arc::ptr_eq(&Empty, &After_A));

							assert_eq!(After_A.len(), 1);

							assert!(
								Empty.is_empty(),

								"published snapshot must stay immutable"
							);

							State
								.AddOrUpdate(
									"scanned.snapshot.b".to_string(),

									Extension("scanned.snapshot.b", "Bee"),
								)
								.await;

							let After_B = Handle.Snapshot();

							assert!(!Arc::ptr_eq(&After_A, &After_B));

							assert_eq!(
								After_A.len(),

								1,

								"published snapshot must stay immutable"
							);

							assert_eq!(After_B.len(), 2);

							// Unchanged entries share their Arc allocation
							// across snapshots.
							let Stored_A_Before = After_B
								.get("scanned.snapshot.a")
								.expect("a in snapshot")
								.clone();

							let Stored_B = After_B
								.get("scanned.snapshot.b")
								.expect("b in snapshot")
								.clone();

							State
								.AddOrUpdate(
									"scanned.snapshot.b".to_string(),

									Extension(
										"scanned.snapshot.b",

										"Bee Updated",
									),
								)
								.await;

							let After_Update = Handle.Snapshot();

							let Stored_A_After = After_Update
								.get("scanned.snapshot.a")
								.expect("a after update")
								.clone();

							let Stored_B_After = After_Update
								.get("scanned.snapshot.b")
								.expect("b after update")
								.clone();

							assert!(
								Arc::ptr_eq(&Stored_A_Before, &Stored_A_After),

								"unchanged entry must be shared"
							);

							assert!(
								!Arc::ptr_eq(&Stored_B, &Stored_B_After),

								"updated entry must be replaced"
							);

							assert_eq!(Stored_B_After.Name, "Bee Updated");

							assert_eq!(
								Stored_B.Name, "Bee",

								"old snapshot value must stay immutable"
							);

							// Clones share the snapshot cell and the actor;
							// writes through a clone are visible through the
							// original.
							let Clone = Handle.clone();

							assert!(Arc::ptr_eq(
								&Handle.Snapshot(),

								&Clone.Snapshot()
							));

							Clone
								.AddOrUpdate(
									"scanned.snapshot.c".to_string(),

									Extension("scanned.snapshot.c", "Cee"),
								)
								.await;

							assert!(Handle.contains_key("scanned.snapshot.c"));

							assert_eq!(Handle.len(), 3);

							assert!(Arc::ptr_eq(
								&Handle.Snapshot(),

								&Clone.Snapshot()
							));

							Clone.Remove("scanned.snapshot.a").await;

							assert!(!Handle.contains_key("scanned.snapshot.a"));

							assert_eq!(Handle.len(), 2);

							assert!(Arc::ptr_eq(
								&Handle.Snapshot(),

								&Clone.Snapshot()
							));

							assert!(
								Handle
									.Snapshot()
									.get("scanned.snapshot.a")
									.is_none()
							);

							assert_eq!(Handle.Read(|Map| Map.len()), 2);
						});
					},
				),

				Verify(
					"concurrent-unique-writes-are-all-retained",

					AddOrUpdate,

					Family,

					|| {
						let State = ScannedExtensions::default();

						Run(async {
							let mut Tasks = Vec::new();

							for Index in 0..12usize {
								let Handle = State.ScannedExtensions.clone();

								Tasks.push(Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
									let Identifier = format!(
										"scanned.concurrent.{Index:02}"
									);

									let Extension = ExtensionDescriptionStateDTO::CreateMinimal(
										json!({ "value": Identifier.clone() }),

										format!("Concurrent {Index}"),

										"1.0.0".to_string(),

										"acme".to_string(),
									)
									.expect("minimal extension");

									Handle
										.AddOrUpdate(Identifier, Extension)
										.await;
								}).expect("Hosted::Execution spawn requires a Tokio runtime"));
							}

							for Task in Tasks {
								Task.await.expect("concurrent writer task");
							}

							assert_eq!(State.Count(), 12);

							let Keys:Vec<String> = State
								.ScannedExtensions
								.range_cloned::<String, _>(..)
								.map(|(Identifier, _)| Identifier)
								.collect();

							let Expected:Vec<String> = (0..12usize)
								.map(|Index| {
									format!("scanned.concurrent.{Index:02}")
								})
								.collect();

							assert_eq!(Keys, Expected);

							for Index in 0..12usize {
								let Identifier =
									format!("scanned.concurrent.{Index:02}");

								assert!(State.Contains(&Identifier));

								assert_eq!(
									State
										.Get(&Identifier)
										.map(|Extension| Extension.Name),

									Some(format!("Concurrent {Index}"))
								);
							}
						});
					},
				),

				Verify(
					"separate-instances-are-independent",

					Read,

					Family,

					|| {
						let First = ScannedExtensions::default();

						let Second = ScannedExtensions::default();

						Run(async {
							First
								.AddOrUpdate(
									"scanned.independent.a".to_string(),

									Extension("scanned.independent.a", "Aye"),
								)
								.await;

							assert_eq!(First.Count(), 1);

							assert!(Second.Count() == 0);

							assert!(Second.GetAll().is_empty());

							assert!(!Second.Contains("scanned.independent.a"));

							assert!(!Arc::ptr_eq(
								&First.ScannedExtensions.Snapshot(),

								&Second.ScannedExtensions.Snapshot()
							));
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorExtensionState"))]
	{
		Unsupported(
			"State::ScannedExtensions",

			"ScannedExtensions",

			"ReactorExtensionState",
		)
	}
}

use bbtree::unsync::BBTreeMap;
