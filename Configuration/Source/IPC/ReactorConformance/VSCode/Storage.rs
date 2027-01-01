//! # LibraryMountain::IPC::ReactorConformance::VSCode::Storage: VS Code storage/memento oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Storage`.
//! - With `ReactorMementos`, exercises the real `ConfigurationState` global and
//!   workspace memento handles against expected value/default/removal/scope
//!   behaviour copied from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/platform/storage/test/
//!   common/storageService.test.ts` (cited per check).
//! - Without `ReactorMementos`, the suite holds one `Unsupported` check naming
//!   the missing feature.
//!
//! ## Limits
//!
//! - Mountain mementos store typed `serde_json::Value`s; VS Code's storage
//!   service coerces values to strings and offers typed getters with defaults.
//!   The checks assert JSON type preservation and explicit `None` absence; the
//!   caller supplies defaults with `unwrap_or`.
//! - Storage targets (`StorageTarget.MACHINE`/`USER`), target-filtered keys,
//!   scoped change events with the external flag, and storeImmediately/flush
//!   are exercised through the `ConfigurationState` memento change registry.
//!   Target metadata is an in-memory sidecar and flush hooks are supplied by
//!   the boot/shutdown owner; direct map mutations bypass the registry.
//! - Each check uses a fresh `ConfigurationState::default()` and unique keys,
//!   so no state leaks between checks.
//! - `VSCode::StorageGaps` is an excluded diagnostics suite whose entries
//!   re-emit the real target-filtered-keys, change-events and store-immediately
//!   checks from this suite.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::Storage` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::Storage";

	#[cfg(feature = "ReactorMementos")]
	{
		use serde_json::json;

		use crate::{
			ApplicationState::State::ConfigurationState::StateConfigurationState as ConfigurationState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Get_Endpoint = "VSCode::Storage::Memento.Get";

		let Set_Endpoint = "VSCode::Storage::Memento.Set";

		let mut Checks:Vec<Check> = Vec::new();

		// Oracle: storageService.test.ts:95-103, 139-142 (get/getNumber/
		// getBoolean/getObject return the supplied default when absent).
		Checks.push(Verify(
			"missing-key-falls-back-to-default",

			Get_Endpoint,

			Family,

			|| {
				let State = ConfigurationState::default();

				assert_eq!(State.GetGlobalMementoValue("test.get"), None);

				assert_eq!(
					State
						.GetGlobalMementoValue("test.get")
						.unwrap_or(json!("foobar")),

					json!("foobar")
				);

				assert_eq!(
					State
						.GetGlobalMementoValue("test.getNumber")
						.unwrap_or(json!(5)),

					json!(5)
				);

				assert_eq!(
					State
						.GetGlobalMementoValue("test.getBoolean")
						.unwrap_or(json!(true)),

					json!(true)
				);

				assert_eq!(
					State
						.GetGlobalMementoValue("test.getObject")
						.unwrap_or(json!({ "foo":"bar" })),

					json!({ "foo":"bar" })
				);
			},
		));

		// Oracle: storageService.test.ts:95-116 (a stored string round-trips
		// and an empty string is a stored value, not an absent key).
		Checks.push(Verify(
			"string-roundtrip-including-empty",

			Set_Endpoint,

			Family,

			|| {
				let State = ConfigurationState::default();

				Run(async {
					State
						.SetGlobalMementoValue(
							"test.get".to_string(),

							json!("foobar"),
						)
						.await;

					assert_eq!(
						State.GetGlobalMementoValue("test.get"),

						Some(json!("foobar"))
					);

					State
						.SetGlobalMementoValue(
							"test.get".to_string(),

							json!(""),
						)
						.await;

					assert_eq!(
						State.GetGlobalMementoValue("test.get"),

						Some(json!(""))
					);
				});
			},
		));

		// Oracle: storageService.test.ts:97-100, 118-128 (numbers and booleans,
		// including 0 and false, round-trip without truthiness coercion).
		Checks.push(Verify(
			"number-and-boolean-preserved",

			Set_Endpoint,

			Family,

			|| {
				let State = ConfigurationState::default();

				Run(async {
					for (Key, Value_) in [
						("test.getNumber", json!(5)),
						("test.getNumberZero", json!(0)),
						("test.getBoolean", json!(true)),
						("test.getBooleanFalse", json!(false)),
					] {
						State
							.SetGlobalMementoValue(
								Key.to_string(),

								Value_.clone(),
							)
							.await;

						assert_eq!(
							State.GetGlobalMementoValue(Key),

							Some(Value_),

							"stored value for {Key}"
						);
					}
				});
			},
		));

		// Oracle: storageService.test.ts:101-103, 130-137 (empty object,
		// arrays and nested objects round-trip as structured values).
		Checks.push(Verify(
			"object-and-array-preserved",

			Set_Endpoint,

			Family,

			|| {
				let State = ConfigurationState::default();

				Run(async {
					for (Key, Value_) in [
						("test.getObject", json!({})),
						("test.getArray", json!([42])),
						("test.getNested", json!({ "foo": {} })),
					] {
						State
							.SetGlobalMementoValue(
								Key.to_string(),

								Value_.clone(),
							)
							.await;

						assert_eq!(
							State.GetGlobalMementoValue(Key),

							Some(Value_),

							"stored value for {Key}"
						);
					}
				});
			},
		));

		// Oracle: storageService.test.ts:26-36, 66-76 (application and
		// workspace scopes hold independent data and clearing one scope does
		// not touch the other).
		Checks.push(Verify(
			"global-and-workspace-scopes-are-independent",

			Get_Endpoint,

			Family,

			|| {
				let State = ConfigurationState::default();

				Run(async {
					State
						.SetGlobalMementoValue(
							"test.get".to_string(),

							json!("application"),
						)
						.await;

					State
						.SetWorkSpaceMementoValue(
							"test.get".to_string(),

							json!("workspace"),
						)
						.await;

					assert_eq!(
						State.GetGlobalMementoValue("test.get"),

						Some(json!("application"))
					);

					assert_eq!(
						State.GetWorkSpaceMementoValue("test.get"),

						Some(json!("workspace"))
					);

					assert_eq!(
						State.GetWorkSpaceMementoValue("application-only"),

						None
					);

					State.ClearGlobalMemento().await;

					assert_eq!(State.GetGlobalMementoValue("test.get"), None);

					assert_eq!(
						State.GetWorkSpaceMementoValue("test.get"),

						Some(json!("workspace"))
					);
				});
			},
		));

		// Oracle: storageService.test.ts:167-179 (remove clears the value)
		// and :195-236 (keys count tracks added and removed values).
		Checks.push(Verify(
			"remove-key-clears-only-that-key",

			"VSCode::Storage::Memento.Remove",

			Family,

			|| {
				let State = ConfigurationState::default();

				Run(async {
					State
						.SetWorkSpaceMementoValue(
							"test.remove".to_string(),

							json!("foobar"),
						)
						.await;

					State
						.SetWorkSpaceMementoValue(
							"test.sibling".to_string(),

							json!(42),
						)
						.await;

					assert_eq!(
						State.GetWorkSpaceMementoValue("test.remove"),

						Some(json!("foobar"))
					);

					State.ClearWorkSpaceMementoValue("test.remove").await;

					assert_eq!(
						State.GetWorkSpaceMementoValue("test.remove"),

						None
					);

					assert_eq!(
						State.GetWorkSpaceMementoValue("test.sibling"),

						Some(json!(42))
					);

					assert_eq!(State.GetWorkSpaceMemento().len(), 1);
				});
			},
		));

		// Oracle: storageService.test.ts:195-236 (keys reflect the stored
		// values) and :181-193 (removing every value leaves no keys).
		Checks.push(Verify(
			"keys-track-stored-values",

			"VSCode::Storage::Memento.Keys",

			Family,

			|| {
				let State = ConfigurationState::default();

				Run(async {
					assert!(State.GetGlobalMemento().is_empty());

					for Index in 0..3u32 {
						State
							.SetGlobalMementoValue(
								format!("test.key{Index}"),

								json!(Index),
							)
							.await;
					}

					assert_eq!(State.GetGlobalMemento().len(), 3);

					for Index in 0..3u32 {
						assert_eq!(
							State.GetGlobalMementoValue(&format!(
								"test.key{Index}"
							)),

							Some(json!(Index))
						);
					}

					State.ClearGlobalMemento().await;

					assert!(State.GetGlobalMemento().is_empty());

					assert_eq!(State.GetGlobalMementoValue("test.key0"), None);
				});
			},
		));

		// Oracle: storageService.test.ts:57-64, 195-236 (keys(scope, target)
		// filters out records whose storage target metadata is not the
		// requested target).
		Checks.push(Verify(
			"target-filtered-keys",

			"VSCode::Storage::StorageService.TargetKeys",

			Family,

			|| {
				use crate::ApplicationState::State::ConfigurationState::MementoChange::Target::Enum as Target;

				let State = ConfigurationState::default();

				Run(async {
					State
						.SetGlobalMementoValueWithTarget(
							"test.machine".to_string(),

							json!(1),

							Target::Machine,
						)
						.await;

					State
						.SetGlobalMementoValueWithTarget(
							"test.user".to_string(),

							json!(2),

							Target::User,
						)
						.await;

					assert_eq!(
						State.GetGlobalMementoKeysForTarget(Target::Machine),

						vec!["test.machine".to_string()]
					);

					assert_eq!(
						State.GetGlobalMementoKeysForTarget(Target::User),

						vec!["test.user".to_string()]
					);

					assert_eq!(
						State.GetGlobalMementoKeys(),

						vec!["test.machine".to_string(), "test.user".to_string()]
					);

					State
						.ClearGlobalMementoValue("test.machine")
						.await;

					assert!(
						State.GetGlobalMementoKeysForTarget(Target::Machine).is_empty()
					);

					assert_eq!(
						State.GetGlobalMementoKeysForTarget(Target::User),

						vec!["test.user".to_string()]
					);
				});
			},
		));

		// Oracle: storageService.test.ts:38-89 (onDidChangeValue emits
		// scope/key-filtered change events carrying the external flag).
		Checks.push(Verify(
			"change-events",

			"VSCode::Storage::StorageService.ChangeEvents",

			Family,

			|| {
				use std::sync::{Arc, Mutex};

				use crate::ApplicationState::State::ConfigurationState::MementoChange::{
					Event::MementoChangeEventRow as MementoEvent,
					Kind::MementoChangeKindEnum as Kind,
					Scope::MementoChangeScopeEnum as Scope,
					Target::Enum as Target,
				};

				let State = ConfigurationState::default();

				let Events = Arc::new(Mutex::new(Vec::<MementoEvent>::new()));

				let Captured = Arc::clone(&Events);

				let _Subscription = State.OnDidChangeMementoValue(
					Scope::Global,

					Some("test.change"),

					move |Event| {
						Captured
							.lock()
							.unwrap_or_else(Hosted::Poison::Recover::Fn)
							.push(Event.clone());
					},
				);

				Run(async {
					State
						.SetMementoValue(
							Scope::Global,

							"test.change".to_string(),

							json!(1),

							Some(Target::Machine),

							true,
						)
						.await;

					State
						.ClearMementoValue(Scope::Global, "test.change", false)
						.await;
				});

				let Captured =
					Events.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

				assert_eq!(Captured.len(), 2);

				assert_eq!(Captured[0].Body.Scope, Scope::Global);

				assert_eq!(Captured[0].Body.Key.as_deref(), Some("test.change"));

				assert_eq!(Captured[0].Body.Target, Some(Target::Machine));

				assert!(Captured[0].Body.External);

				assert_eq!(Captured[0].Body.Kind, Kind::Set);

				assert_eq!(Captured[0].Body.NewValue, Some(json!(1)));

				assert_eq!(Captured[1].Body.Kind, Kind::Clear);

				assert_eq!(Captured[1].Body.NewValue, None);

				assert!(!Captured[1].Body.External);
			},
		));

		// Oracle: storageService.test.ts:181-193 (storeImmediately stores then
		// removes a value in every scope and flushes).
		Checks.push(Verify(
			"store-immediately",

			"VSCode::Storage::StorageService.StoreImmediately",

			Family,

			|| {
				use std::{
					future::Future,
					pin::Pin,
					sync::{
						Arc,
						atomic::{AtomicUsize, Ordering},
					},
				};

				use crate::ApplicationState::State::ConfigurationState::MementoChange::Target::Enum as Target;

				let State = ConfigurationState::default();

				let Flushes = Arc::new(AtomicUsize::new(0));

				let Counter = Arc::clone(&Flushes);

				let _Hook = State.RegisterMementoFlushHook(
					move || -> Pin<Box<dyn Future<Output = ()> + Send>> {
						let Counter = Arc::clone(&Counter);

						Box::pin(async move {
							let _ = Counter.fetch_add(1, Ordering::SeqCst);
						})
					},
				);

				Run(async {
					State
						.StoreImmediatelyGlobalMementoValue(
							"test.immediate".to_string(),

							Some(json!(42)),

							Target::Machine,
						)
						.await;

					assert_eq!(
						State.GetGlobalMementoValue("test.immediate"),

						Some(json!(42))
					);

					assert_eq!(
						State.GetGlobalMementoKeysForTarget(Target::Machine),

						vec!["test.immediate".to_string()]
					);

					assert_eq!(Flushes.load(Ordering::SeqCst), 1);

					State
						.StoreImmediatelyGlobalMementoValue(
							"test.immediate".to_string(),

							None,

							Target::Machine,
						)
						.await;

					assert_eq!(
						State.GetGlobalMementoValue("test.immediate"),

						None
					);

					assert_eq!(Flushes.load(Ordering::SeqCst), 2);
				});
			},
		));

		Suite::new("VSCode::Storage", Family, Checks)
	}

	#[cfg(not(feature = "ReactorMementos"))]
	{
		Suite::new(
			"VSCode::Storage",

			Family,

			vec![Check::Unsupported(
				"VSCode::Storage/feature-off",

				"VSCode::Storage::Memento",

				Family,

				"ReactorMementos not compiled: no memento storage handle is available to exercise",
			)],
		)
	}
}
