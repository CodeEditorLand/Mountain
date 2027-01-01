//! # LibraryMountain::IPC::ReactorConformance::State::ExtensionMetadata: extension-metadata reactor checks
//!
//! ## Contract
//!
//! - With `ReactorExtensionMetadata`, exercises the real process-global
//!   extension metadata handle through the public `Merge`, `Get`, `Remove` and
//!   `Clear` operations: merge into missing, shallow merge/overwrite, detached
//!   reads, remove existence results and clear removed counts.
//! - A local `Reactor::Handle::Handle` exercises snapshot reads, immutable
//!   snapshot publication, typed async reads (`GetAsync`, `GetAllAsync`,
//!   `LenAsync`, `ContainsAsync`), cloned-handle sharing and concurrent
//!   merges/clears.
//! - Without `ReactorExtensionMetadata`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   `OnceLock<Mutex<BBTreeMap>>` implementation is not compared in process.
//! - The process-global store is shared with every caller in the process, so
//!   the global checks serialize on a process-wide guard, use unique
//!   identifiers and clean up after themselves. The `Clear` check reports at
//!   least the entries it seeded so an unrelated concurrent writer cannot make
//!   it flaky; exact removed counts are verified on the local handle.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `ExtensionMetadata` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorExtensionMetadata")]
	{
		use std::{
			ops::ControlFlow,
			sync::{
				Arc,
				atomic::{AtomicU64, Ordering},
			},
		};

		use bbtree::BBTreeMap;

		use serde_json::{Map, Value, json};

		use crate::{
			ApplicationState::State::FeatureState::ExtensionMetadata::{
				self,
				Reactor::Handle::Handle as MetadataHandle,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "ExtensionMetadata";

		/// Serializes every global-store check in this process so `Clear`
		/// cannot race another conformance run's seeded entries.
		fn GlobalGuard() -> parking_lot::MutexGuard<'static, ()> {
			ExtensionMetadata::TestGuard()
		}

		/// Returns a fresh extension identifier for one check.
		fn Unique(Prefix:&str) -> String {
			static NEXT:AtomicU64 = AtomicU64::new(0);

			format!(
				"conformance.wave6.{Prefix}.{}.{}",

				std::process::id(),

				NEXT.fetch_add(1, Ordering::Relaxed)
			)
		}

		/// Builds a metadata object from a JSON object literal.
		fn Fields(Value:Value) -> Map<String, Value> {
			Value.as_object().expect("metadata object").clone()
		}

		/// Returns the identifiers of a snapshot map in ascending order.
		fn Keys(Map:&BBTreeMap<String, Value>) -> Vec<String> {
			let mut Keys = Vec::new();

			let _ = Map.scan::<String, ()>(.., |Key, _| {
				Keys.push(Key.clone());

				ControlFlow::Continue(())
			});

			Keys
		}

		Suite::new(
			"State::ExtensionMetadata",

			Family,

			vec![
				Verify(
					"merge-creates-and-shallow-merges",

					"ExtensionMetadata::Merge",

					Family,

					|| {
						let _Guard = GlobalGuard();

						Run(async {
							let First = Unique("merge.first");

							let Metadata = Fields(
								json!({ "pinned":true, "preRelease":false }),
							);

							let Merged =
								ExtensionMetadata::Merge::Fn(&First, &Metadata)
									.await;

							assert_eq!(
								Merged,

								json!({ "pinned":true, "preRelease":false }),

								"merge into a missing identifier creates the entry"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&First),

								Some(Merged),

								"merged entry is readable"
							);

							let Metadata = Fields(
								json!({ "preRelease":true, "uuid":"u-1" }),
							);

							let Merged =
								ExtensionMetadata::Merge::Fn(&First, &Metadata)
									.await;

							assert_eq!(
								Merged,

								json!({ "pinned":true, "preRelease":true, "uuid":"u-1" }),

								"shallow merge keeps existing fields, overwrites overlaps and adds new fields"
							);

							let Empty = Fields(json!({}));

							let Merged =
								ExtensionMetadata::Merge::Fn(&First, &Empty)
									.await;

							assert_eq!(
								Merged,

								json!({ "pinned":true, "preRelease":true, "uuid":"u-1" }),

								"merging an empty object leaves the entry unchanged"
							);

							let Nested = Unique("merge.nested");

							let Metadata = Fields(
								json!({ "keep":1, "nested":{ "a":1, "b":2 } }),
							);

							let Merged = ExtensionMetadata::Merge::Fn(
								&Nested, &Metadata,
							)
							.await;

							assert_eq!(
								Merged,

								json!({ "keep":1, "nested":{ "a":1, "b":2 } })
							);

							let Metadata =
								Fields(json!({ "nested":{ "a":9 } }));

							let Merged = ExtensionMetadata::Merge::Fn(
								&Nested, &Metadata,
							)
							.await;

							assert_eq!(
								Merged,

								json!({ "keep":1, "nested":{ "a":9 } }),

								"nested objects replace the stored one whole"
							);

							let Empty_Entry = Unique("merge.empty");

							let Merged = ExtensionMetadata::Merge::Fn(
								&Empty_Entry,

								&Empty,
							)
							.await;

							assert_eq!(
								Merged,

								json!({}),

								"merging an empty object into a missing identifier stores an empty object"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&Empty_Entry),

								Some(json!({})),

								"empty merged entry is stored"
							);

							// Identifiers are stored verbatim (callers
							// lowercase before calling).
							let Case = Unique("merge.Case");

							let Lower = Case.to_lowercase();

							assert_ne!(Case, Lower);

							let Metadata = Fields(json!({ "pinned":true }));

							let _ =
								ExtensionMetadata::Merge::Fn(&Case, &Metadata)
									.await;

							assert!(
								ExtensionMetadata::Get::Fn(&Case).is_some(),

								"identifiers are stored verbatim"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&Lower),

								None,

								"identifiers are case-sensitive"
							);

							for ID in
								[&First, &Nested, &Empty_Entry, &Case, &Lower]
							{
								let _ = ExtensionMetadata::Remove::Fn(ID).await;
							}
						});
					},
				),

				Verify(
					"get-returns-detached-latest-values",

					"ExtensionMetadata::Get",

					Family,

					|| {
						let _Guard = GlobalGuard();

						Run(async {
							let ID = Unique("get");

							assert_eq!(
								ExtensionMetadata::Get::Fn(&ID),

								None,

								"a missing identifier reads None"
							);

							let Metadata =
								Fields(json!({ "pinned":true, "uuid":"u-1" }));

							let Merged =
								ExtensionMetadata::Merge::Fn(&ID, &Metadata)
									.await;

							assert_eq!(
								ExtensionMetadata::Get::Fn(&ID),

								Some(Merged.clone()),

								"get returns the merged object"
							);

							let mut Detached = ExtensionMetadata::Get::Fn(&ID)
								.expect("stored entry");

							Detached["pinned"] = json!(false);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&ID),

								Some(Merged),

								"mutating a returned clone must not change the store"
							);

							let Metadata = Fields(json!({ "pinned":false }));

							let Merged =
								ExtensionMetadata::Merge::Fn(&ID, &Metadata)
									.await;

							assert_eq!(
								Merged,

								json!({ "pinned":false, "uuid":"u-1" }),

								"merge overwrites the overlapping field"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&ID),

								Some(json!({ "pinned":false, "uuid":"u-1" })),

								"get observes the latest write"
							);

							let mut Returned = Merged;

							Returned["pinned"] = json!(true);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&ID),

								Some(json!({ "pinned":false, "uuid":"u-1" })),

								"mutating a merge reply must not change the store"
							);

							assert_eq!(
								ExtensionMetadata::Remove::Fn(&ID).await,

								true,

								"cleanup remove reports the entry existed"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&ID),

								None,

								"a removed identifier reads None"
							);
						});
					},
				),

				Verify(
					"remove-reports-existence-and-drops-only-that-entry",

					"ExtensionMetadata::Remove",

					Family,

					|| {
						let _Guard = GlobalGuard();

						Run(async {
							let Keep = Unique("remove.keep");

							let Drop_ = Unique("remove.drop");

							let Metadata = Fields(json!({ "pinned":true }));

							let _ =
								ExtensionMetadata::Merge::Fn(&Keep, &Metadata)
									.await;

							let _ =
								ExtensionMetadata::Merge::Fn(&Drop_, &Metadata)
									.await;

							assert_eq!(
								ExtensionMetadata::Remove::Fn(&Drop_).await,

								true,

								"first remove reports the entry existed"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&Drop_),

								None,

								"removed entry is gone"
							);

							assert_eq!(
								ExtensionMetadata::Remove::Fn(&Drop_).await,

								false,

								"second remove reports absence"
							);

							let Missing = Unique("remove.missing");

							assert_eq!(
								ExtensionMetadata::Remove::Fn(&Missing).await,

								false,

								"removing a missing identifier reports absence"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&Keep),

								Some(json!({ "pinned":true })),

								"removing one entry leaves siblings intact"
							);

							assert_eq!(
								ExtensionMetadata::Remove::Fn(&Keep).await,

								true
							);

							assert_eq!(ExtensionMetadata::Get::Fn(&Keep), None);
						});
					},
				),

				Verify(
					"clear-reports-removed-count-and-empties-store",

					"ExtensionMetadata::Clear",

					Family,

					|| {
						let _Guard = GlobalGuard();

						Run(async {
							let First = Unique("clear.first");

							let Second = Unique("clear.second");

							let Metadata = Fields(json!({ "pinned":true }));

							let _ =
								ExtensionMetadata::Merge::Fn(&First, &Metadata)
									.await;

							let _ = ExtensionMetadata::Merge::Fn(
								&Second, &Metadata,
							)
							.await;

							let Removed = ExtensionMetadata::Clear::Fn().await;

							assert!(
								Removed >= 2,

								"clear must report at least the two seeded entries, got {Removed}"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&First),

								None,

								"first cleared entry is gone"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&Second),

								None,

								"second cleared entry is gone"
							);

							// Seeding again still reports the removed entry and
							// empties the store.
							let Third = Unique("clear.third");

							let _ =
								ExtensionMetadata::Merge::Fn(&Third, &Metadata)
									.await;

							let Removed = ExtensionMetadata::Clear::Fn().await;

							assert!(
								Removed >= 1,

								"clear must report the re-seeded entry, got {Removed}"
							);

							assert_eq!(
								ExtensionMetadata::Get::Fn(&Third),

								None,

								"re-seeded entry is gone"
							);
						});
					},
				),

				Verify(
					"snapshot-reads-reflect-writes-and-stay-immutable",

					"ExtensionMetadata::Snapshot",

					Family,

					|| {
						let _Guard = GlobalGuard();

						Run(async {
							let State = MetadataHandle::new();

							let Empty = State.Snapshot();

							assert!(Empty.is_empty());

							assert_eq!(State.Len(), 0);

							assert!(State.IsEmpty());

							assert_eq!(State.Get("acme.missing"), None);

							assert!(!State.Contains("acme.missing"));

							assert!(State.GetAll().is_empty());

							let Merged = State
								.Merge(
									"acme.b",

									&Fields(json!({ "pinned":true })),
								)
								.await
								.expect("merge acme.b");

							assert_eq!(Merged, json!({ "pinned":true }));

							let Merged = State
								.Merge(
									"acme.a",

									&Fields(json!({ "preRelease":true })),
								)
								.await
								.expect("merge acme.a");

							assert_eq!(Merged, json!({ "preRelease":true }));

							let First = State.Snapshot();

							assert!(
								!Arc::ptr_eq(&Empty, &First),

								"a write publishes a fresh snapshot"
							);

							assert!(
								Empty.is_empty(),

								"the old snapshot must stay immutable"
							);

							assert_eq!(State.Len(), 2);

							assert!(State.Contains("acme.a"));

							assert_eq!(
								State.Get("acme.a"),

								Some(json!({ "preRelease":true }))
							);

							assert_eq!(
								State.Get("acme.b"),

								Some(json!({ "pinned":true }))
							);

							assert_eq!(
								Keys(&First),

								vec![
									"acme.a".to_string(),

									"acme.b".to_string()
								],

								"entries are ordered by ascending identifier"
							);

							// Merging into an existing identifier
							// shallow-merges fields and publishes a new
							// snapshot without changing the key count.
							let Merged = State
								.Merge(
									"acme.a",

									&Fields(
										json!({ "pinned":true, "preRelease":false }),
									),
								)
								.await
								.expect("merge acme.a again");

							assert_eq!(
								Merged,

								json!({ "preRelease":false, "pinned":true })
							);

							let Second = State.Snapshot();

							assert!(!Arc::ptr_eq(&First, &Second));

							assert_eq!(
								First
									.read("acme.a", |_, Stored| Stored.clone()),

								Some(json!({ "preRelease":true })),

								"the previous snapshot keeps its old value"
							);

							assert_eq!(
								Second
									.read("acme.a", |_, Stored| Stored.clone()),

								Some(
									json!({ "preRelease":false, "pinned":true })
								)
							);

							assert_eq!(State.Len(), 2);

							// Removal publishes a new snapshot; the previous
							// snapshot is intact.
							assert_eq!(
								State.Remove("acme.b").await,

								Some(true)
							);

							let Third = State.Snapshot();

							assert!(!Arc::ptr_eq(&Second, &Third));

							assert_eq!(
								Second
									.read("acme.b", |_, Stored| Stored.clone()),

								Some(json!({ "pinned":true }))
							);

							assert!(!Third.contains_key("acme.b"));

							assert_eq!(State.Len(), 1);

							assert_eq!(
								State.Remove("acme.b").await,

								Some(false)
							);

							let Fourth = State.Snapshot();

							assert!(
								!Arc::ptr_eq(&Third, &Fourth),

								"remove publishes a fresh snapshot even when absent"
							);

							// Clearing publishes the empty snapshot and reports
							// the removed count; the previous snapshot is
							// intact.
							assert_eq!(State.Clear().await, Some(1));

							let Fifth = State.Snapshot();

							assert!(!Arc::ptr_eq(&Fourth, &Fifth));

							assert_eq!(
								Fourth
									.read("acme.a", |_, Stored| Stored.clone()),

								Some(
									json!({ "preRelease":false, "pinned":true })
								)
							);

							assert!(Fifth.is_empty());

							assert_eq!(State.Len(), 0);

							assert_eq!(State.Clear().await, Some(0));

							// Returned values are detached clones: mutating
							// them cannot change the stored entry.
							let _ = State
								.Merge(
									"acme.c",

									&Fields(json!({ "pinned":true })),
								)
								.await;

							let mut Detached =
								State.Get("acme.c").expect("stored acme.c");

							Detached["pinned"] = json!(false);

							assert_eq!(
								State.Get("acme.c"),

								Some(json!({ "pinned":true })),

								"mutating a snapshot read must not change the store"
							);
						});
					},
				),

				Verify(
					"typed-read-commands-match-snapshot-reads",

					"ExtensionMetadata::Handle",

					Family,

					|| {
						let _Guard = GlobalGuard();

						Run(async {
							let State = MetadataHandle::new();

							assert_eq!(
								State.GetAsync("acme.missing").await,

								None
							);

							assert_eq!(
								State.ContainsAsync("acme.missing").await,

								Some(false)
							);

							assert_eq!(State.LenAsync().await, Some(0));

							assert!(
								State
									.GetAllAsync()
									.await
									.expect("typed get all")
									.is_empty()
							);

							let Merged = State
								.Merge(
									"acme.typed",

									&Fields(json!({ "pinned":true })),
								)
								.await
								.expect("merge typed");

							assert_eq!(Merged, json!({ "pinned":true }));

							assert_eq!(
								State.GetAsync("acme.typed").await,

								Some(json!({ "pinned":true }))
							);

							assert_eq!(
								State.ContainsAsync("acme.typed").await,

								Some(true)
							);

							assert_eq!(State.LenAsync().await, Some(1));

							let All = State
								.GetAllAsync()
								.await
								.expect("typed get all after write");

							assert_eq!(
								Keys(&All),

								vec!["acme.typed".to_string()]
							);

							assert_eq!(
								All.read("acme.typed", |_, Stored| {
									Stored.clone()
								}),

								Some(json!({ "pinned":true }))
							);

							// Async reads are linearized with the writes that
							// precede them.
							let Merged = State
								.Merge(
									"acme.typed",

									&Fields(json!({ "preRelease":true })),
								)
								.await
								.expect("merge typed again");

							assert_eq!(
								Merged,

								json!({ "pinned":true, "preRelease":true })
							);

							assert_eq!(
								State.GetAsync("acme.typed").await,

								Some(
									json!({ "pinned":true, "preRelease":true })
								)
							);

							assert_eq!(State.LenAsync().await, Some(1));

							assert_eq!(
								State.Remove("acme.typed").await,

								Some(true)
							);

							assert_eq!(
								State.GetAsync("acme.typed").await,

								None
							);

							assert_eq!(
								State.ContainsAsync("acme.typed").await,

								Some(false)
							);

							assert_eq!(State.LenAsync().await, Some(0));

							assert!(
								State
									.GetAllAsync()
									.await
									.expect("typed get all after remove")
									.is_empty()
							);
						});
					},
				),

				Verify(
					"cloned-handles-share-actor-and-concurrent-merges-survive",

					"ExtensionMetadata::Handle",

					Family,

					|| {
						let _Guard = GlobalGuard();

						Run(async {
							let State = MetadataHandle::new();

							let Clone = State.clone();

							assert!(
								Arc::ptr_eq(
									&Clone.Snapshot(),

									&State.Snapshot()
								),

								"clones must share the latest snapshot"
							);

							let Merged = Clone
								.Merge(
									"acme.clone",

									&Fields(json!({ "pinned":true })),
								)
								.await
								.expect("clone merge");

							assert_eq!(Merged, json!({ "pinned":true }));

							assert_eq!(
								State.Get("acme.clone"),

								Some(json!({ "pinned":true })),

								"clone write must be visible through the original handle"
							);

							assert_eq!(State.Len(), 1);

							// Concurrent merges into unique identifiers all
							// survive, and each reply observes its own write.
							let mut Tasks = Vec::new();

							for Index in 0..16u32 {
								let State = State.clone();

								Tasks.push(Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
									let ID = format!("publisher.ext-{Index}");

									let Merged = State
										.Merge(
											&ID,

											&Fields(
												json!({ "index":Index, "pinned":Index % 2 == 0 }),
											),
										)
										.await
										.expect("concurrent merge");

									assert_eq!(
										Merged.get("index"),

										Some(&json!(Index))
									);

									assert_eq!(
										State.Get(&ID),

										Some(Merged),

										"the reply is sent after the snapshot is published"
									);
								}).expect("Hosted::Execution spawn requires a Tokio runtime"));
							}

							for Task in Tasks {
								Task.await.expect("concurrent merge task");
							}

							assert_eq!(State.Len(), 17);

							for Index in 0..16u32 {
								assert!(State.Contains(&format!(
									"publisher.ext-{Index}"
								)));
							}

							// Concurrent merges into one identifier add
							// distinct fields: the actor serializes each
							// read-modify-write so none is lost.
							let mut Tasks = Vec::new();

							for Index in 0..16u32 {
								let State = State.clone();

								Tasks.push(Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
									let mut Metadata = Map::new();

									Metadata.insert(
										format!("field{Index}"),

										json!(Index),
									);

									State
										.Merge("publisher.shared", &Metadata)
										.await
										.expect("shared merge");
								}).expect("Hosted::Execution spawn requires a Tokio runtime"));
							}

							for Task in Tasks {
								Task.await.expect("shared merge task");
							}

							let Shared = State
								.Get("publisher.shared")
								.expect("shared metadata");

							let SharedFields =
								Shared.as_object().expect("shared object");

							assert_eq!(
								SharedFields.len(),

								16,

								"every concurrent merge field must survive"
							);

							for Index in 0..16u32 {
								assert_eq!(
									SharedFields.get(&format!("field{Index}")),

									Some(&json!(Index)),

									"missing concurrent field{Index}"
								);
							}

							assert_eq!(State.Len(), 18);

							// Concurrent clears report disjoint removed counts
							// that sum to the seeded entry count and end empty.
							let mut Clears = Vec::new();

							for _ in 0..8u32 {
								let State = State.clone();

								Clears.push(Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
									State.Clear().await.expect("clear")
								}).expect("Hosted::Execution spawn requires a Tokio runtime"));
							}

							let mut Removed = 0usize;

							for Task in Clears {
								Removed += Task.await.expect("clear task");
							}

							assert_eq!(
								Removed, 18,

								"concurrent clears must partition the removed entries"
							);

							assert!(State.IsEmpty());

							assert_eq!(State.Len(), 0);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorExtensionMetadata"))]
	{
		Unsupported(
			"State::ExtensionMetadata",

			"ExtensionMetadata",

			"ReactorExtensionMetadata",
		)
	}
}
