//! # LibraryMountain::IPC::ReactorConformance::State::ProviderRegistration: provider-registration reactor checks
//!
//! ## Contract
//!
//! - With `ReactorExtensionState`, exercises the real `ProviderRegistration`
//!   handle: default reads, registration and ascending-handle reads, language
//!   selection, replacement under a unique handle, unregister existence
//!   results, immutable copy-on-write snapshots with shared unchanged entries,
//!   clone sharing, concurrent unique registrations and instance independence,
//!   all on the shared conformance runtime.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   non-reactor path is compiled out under this feature and is not compared in
//!   process.
//! - Each check uses a fresh `ProviderRegistration` handle and check-specific
//!   handles; no process-global table is shared.
//! - Records are built directly from the public `ProviderRegistrationDTO`
//!   fields; `MatchesSelector` behaviour beyond language selection is not
//!   re-tested here.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `ProviderRegistration` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorExtensionState")]
	{
		use std::{ops::ControlFlow, sync::Arc};

		use Common::LanguageFeature::DTO::ProviderType;

		use serde_json::json;

		use crate::{
			ApplicationState::{
				DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
				State::ExtensionState::ProviderRegistration::{
					Reactor::Handle::Handle as ProviderHandle,
					ExtensionStateProviderRegistrationRow as ProviderRegistration,
				},
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "ProviderRegistration";

		let Read = "ProviderRegistration::Read";

		let RegisterProvider = "ProviderRegistration::RegisterProvider";

		let UnregisterProvider = "ProviderRegistration::UnregisterProvider";

		let Snapshot = "ProviderRegistration::Snapshot";

		let Provider = |Handle:u32, Language:&str| {
			ProviderRegistrationDTO {
				ExtensionIdentifier:json!("ext.one"),

				Handle,

				Options:None,

				ProviderType:ProviderType::DTOProviderType::Hover,

				Selector:json!([{ "language": Language }]),

				SideCarIdentifier:"cocoon-main".to_string(),
			}
		};

		Suite::new(
			"State::ProviderRegistration",

			Family,

			vec![
				Verify(
					"default-is-empty-and-reads-are-side-effect-free",

					Read,

					Family,

					|| {
						let State = ProviderRegistration::default();

						assert!(State.GetProviders().is_empty());

						assert!(State.GetProvider(0).is_none());

						assert!(State.GetProvider(404).is_none());

						assert!(
							State.GetProvidersForLanguage("rust").is_empty()
						);

						assert!(State.LanguageProviders.is_empty());

						assert_eq!(State.LanguageProviders.len(), 0);

						assert!(
							State.LanguageProviders.Read(|Map| Map.is_empty())
						);

						assert!(State.LanguageProviders.Snapshot().is_empty());

						assert_eq!(
							State.LanguageProviders.read(&0u64, |_, _| ()),

							None
						);

						assert_eq!(
							State
								.LanguageProviders
								.scan::<u64, ()>(.., |_, _| {
									ControlFlow::Continue(())
								}),

							None
						);

						assert_eq!(
							State
								.LanguageProviders
								.range_cloned::<u64, _>(..)
								.count(),

							0
						);

						assert!(!State.LanguageProviders.contains_key(&0u64));

						// A constructed handle is also empty outside a Tokio
						// runtime; the actor starts lazily on the first write.
						let Constructed = ProviderHandle::new();

						assert!(Constructed.is_empty());

						assert_eq!(Constructed.len(), 0);
					},
				),

				Verify(
					"register-lookup-and-ordered-reads",

					RegisterProvider,

					Family,

					|| {
						let State = ProviderRegistration::default();

						Run(async {
							// Register out of handle order; reads stay in
							// ascending handle order like the default map.
							State
								.RegisterProvider(9, Provider(9, "rust"))
								.await;

							State
								.RegisterProvider(3, Provider(3, "typescript"))
								.await;

							State
								.RegisterProvider(7, Provider(7, "rust"))
								.await;

							let All = State.GetProviders();

							assert_eq!(All.len(), 3);

							for Handle in [3u32, 7, 9] {
								assert_eq!(
									All.get(&Handle)
										.map(|Provider| Provider.Handle),

									Some(Handle)
								);
							}

							assert_eq!(
								State
									.GetProvider(3)
									.map(|Provider| Provider.Handle),

								Some(3)
							);

							assert!(State.GetProvider(4).is_none());

							// `GetProvidersForLanguage` preserves ascending
							// scan order.
							assert_eq!(
								State
									.GetProvidersForLanguage("rust")
									.into_iter()
									.map(|Provider| Provider.Handle)
									.collect::<Vec<_>>(),

								vec![7, 9]
							);

							assert_eq!(
								State
									.GetProvidersForLanguage("typescript")
									.into_iter()
									.map(|Provider| Provider.Handle)
									.collect::<Vec<_>>(),

								vec![3]
							);

							assert!(
								State.GetProvidersForLanguage("go").is_empty()
							);

							let Keys:Vec<u64> = State
								.LanguageProviders
								.range_cloned::<u64, _>(..)
								.map(|(Handle, _)| Handle)
								.collect();

							assert_eq!(Keys, vec![3, 7, 9]);

							// Read facade parity with the ordered map.
							assert!(
								State.LanguageProviders.contains_key(&7u64)
							);

							assert!(
								State.LanguageProviders.contains_key(&9u64)
							);

							assert!(
								!State.LanguageProviders.contains_key(&404u64)
							);

							assert!(!State.LanguageProviders.is_empty());

							assert_eq!(State.LanguageProviders.len(), 3);

							assert_eq!(
								State
									.LanguageProviders
									.read(&3u64, |Key, Provider| {
										(*Key, Provider.Handle)
									}),

								Some((3, 3))
							);

							assert_eq!(
								State
									.LanguageProviders
									.read(&404u64, |_, _| ()),

								None
							);

							let mut Visited:Vec<u64> = Vec::new();

							let Broke = State
								.LanguageProviders
								.scan::<u64, u32>(.., |Handle, _| {
									Visited.push(*Handle);

									if *Handle == 7 {
										return ControlFlow::Break(7);
									}

									ControlFlow::Continue(())
								});

							assert_eq!(Broke, Some(7));

							assert_eq!(Visited, vec![3, 7]);

							assert_eq!(
								State
									.LanguageProviders
									.scan::<u64, ()>(.., |_, _| {
										ControlFlow::Continue(())
									}),

								None
							);
						});
					},
				),

				Verify(
					"replace-updates-unique-handle-in-place",

					RegisterProvider,

					Family,

					|| {
						let State = ProviderRegistration::default();

						Run(async {
							State
								.RegisterProvider(7, Provider(7, "rust"))
								.await;

							State
								.RegisterProvider(9, Provider(9, "rust"))
								.await;

							State
								.RegisterProvider(3, Provider(3, "typescript"))
								.await;

							// Replacement overwrites the handle in place (no
							// duplicate key).
							State.RegisterProvider(7, Provider(7, "go")).await;

							assert_eq!(State.GetProviders().len(), 3);

							assert_eq!(State.LanguageProviders.len(), 3);

							let Replaced = State
								.GetProvider(7)
								.expect("replaced provider");

							assert_eq!(Replaced.Handle, 7);

							assert_eq!(
								Replaced.Selector,

								json!([{ "language": "go" }])
							);

							assert_eq!(
								State
									.GetProvidersForLanguage("rust")
									.into_iter()
									.map(|Provider| Provider.Handle)
									.collect::<Vec<_>>(),

								vec![9]
							);

							assert_eq!(
								State
									.GetProvidersForLanguage("go")
									.into_iter()
									.map(|Provider| Provider.Handle)
									.collect::<Vec<_>>(),

								vec![7]
							);

							let Keys:Vec<u64> = State
								.LanguageProviders
								.range_cloned::<u64, _>(..)
								.map(|(Handle, _)| Handle)
								.collect();

							assert_eq!(Keys, vec![3, 7, 9]);

							// Replacement does not disturb other providers.
							assert_eq!(
								State
									.GetProvider(3)
									.map(|Provider| Provider.Handle),

								Some(3)
							);

							assert_eq!(
								State
									.GetProvider(9)
									.map(|Provider| Provider.Handle),

								Some(9)
							);
						});
					},
				),

				Verify(
					"unregister-reports-existence-and-removes-only-target",

					UnregisterProvider,

					Family,

					|| {
						let State = ProviderRegistration::default();

						Run(async {
							State
								.RegisterProvider(3, Provider(3, "typescript"))
								.await;

							State
								.RegisterProvider(7, Provider(7, "rust"))
								.await;

							State
								.RegisterProvider(9, Provider(9, "rust"))
								.await;

							// Unregistering an absent handle reports `false`
							// and changes nothing.
							assert!(!State.UnregisterProvider(404).await);

							assert_eq!(State.GetProviders().len(), 3);

							// Unregistering a present handle removes it; a
							// second unregister reports `false`.
							assert!(State.UnregisterProvider(9).await);

							assert!(State.GetProvider(9).is_none());

							assert_eq!(State.GetProviders().len(), 2);

							assert_eq!(
								State
									.GetProvider(7)
									.map(|Provider| Provider.Handle),

								Some(7)
							);

							assert_eq!(
								State
									.GetProvider(3)
									.map(|Provider| Provider.Handle),

								Some(3)
							);

							assert!(!State.UnregisterProvider(9).await);

							assert_eq!(State.GetProviders().len(), 2);

							assert!(State.UnregisterProvider(3).await);

							assert!(State.UnregisterProvider(7).await);

							assert!(State.GetProviders().is_empty());

							assert!(State.LanguageProviders.is_empty());

							assert_eq!(State.LanguageProviders.len(), 0);
						});
					},
				),

				Verify(
					"snapshots-are-immutable-copy-on-write",

					Snapshot,

					Family,

					|| {
						let State = ProviderRegistration::default();

						let Handle = State.LanguageProviders.clone();

						Run(async {
							let Empty = Handle.Snapshot();

							assert!(Empty.is_empty());

							State
								.RegisterProvider(1, Provider(1, "rust"))
								.await;

							let After_One = Handle.Snapshot();

							assert!(!Arc::ptr_eq(&Empty, &After_One));

							assert_eq!(After_One.len(), 1);

							assert!(
								Empty.is_empty(),

								"published snapshot must stay immutable"
							);

							State
								.RegisterProvider(2, Provider(2, "typescript"))
								.await;

							let After_Two = Handle.Snapshot();

							assert!(!Arc::ptr_eq(&After_One, &After_Two));

							assert_eq!(After_One.len(), 1);

							assert_eq!(After_Two.len(), 2);

							// Unchanged providers share their Arc allocation
							// across snapshots.
							let Stored_One = After_Two
								.get(&1u64)
								.expect("provider 1")
								.clone();

							let Stored_Two = After_Two
								.get(&2u64)
								.expect("provider 2")
								.clone();

							State.RegisterProvider(2, Provider(2, "go")).await;

							let After_Update = Handle.Snapshot();

							let Stored_One_After = After_Update
								.get(&1u64)
								.expect("provider 1 after update")
								.clone();

							let Stored_Two_After = After_Update
								.get(&2u64)
								.expect("provider 2 after update")
								.clone();

							assert!(
								Arc::ptr_eq(&Stored_One, &Stored_One_After),

								"unchanged provider must be shared"
							);

							assert!(
								!Arc::ptr_eq(&Stored_Two, &Stored_Two_After),

								"updated provider must be replaced"
							);

							assert_eq!(
								Stored_Two_After.Selector,

								json!([{ "language": "go" }])
							);

							assert_eq!(
								Stored_Two.Selector,

								json!([{ "language": "typescript" }]),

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
								.RegisterProvider(3, Provider(3, "python"))
								.await;

							assert!(Handle.contains_key(&3u64));

							assert_eq!(Handle.len(), 3);

							assert!(Arc::ptr_eq(
								&Handle.Snapshot(),

								&Clone.Snapshot()
							));

							assert!(Clone.UnregisterProvider(1).await);

							assert!(!Handle.contains_key(&1u64));

							assert_eq!(Handle.len(), 2);

							assert!(Arc::ptr_eq(
								&Handle.Snapshot(),

								&Clone.Snapshot()
							));

							assert_eq!(Handle.Read(|Map| Map.len()), 2);
						});
					},
				),

				Verify(
					"concurrent-unique-registrations-are-all-retained",

					RegisterProvider,

					Family,

					|| {
						let State = ProviderRegistration::default();

						Run(async {
							let mut Tasks = Vec::new();

							for Index in 0..12u32 {
								let Handle = State.LanguageProviders.clone();

								Tasks.push(Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
									let Handle_Number = 100 + Index;

									let Language = if Index % 2 == 0 {
										"rust"
									} else {
										"typescript"
									};

									Handle
										.RegisterProvider(
											Handle_Number,

											Provider(Handle_Number, Language),
										)
										.await;
								}).expect("Hosted::Execution spawn requires a Tokio runtime"));
							}

							for Task in Tasks {
								Task.await
									.expect("concurrent registration task");
							}

							assert_eq!(State.GetProviders().len(), 12);

							let Keys:Vec<u64> = State
								.LanguageProviders
								.range_cloned::<u64, _>(..)
								.map(|(Handle, _)| Handle)
								.collect();

							let Expected:Vec<u64> =
								(0..12u64).map(|Index| 100 + Index).collect();

							assert_eq!(Keys, Expected);

							assert_eq!(
								State
									.GetProvidersForLanguage("rust")
									.into_iter()
									.map(|Provider| Provider.Handle)
									.collect::<Vec<_>>(),

								vec![100, 102, 104, 106, 108, 110]
							);

							assert_eq!(
								State
									.GetProvidersForLanguage("typescript")
									.into_iter()
									.map(|Provider| Provider.Handle)
									.collect::<Vec<_>>(),

								vec![101, 103, 105, 107, 109, 111]
							);

							for Index in 0..12u32 {
								let Handle_Number = 100 + Index;

								assert_eq!(
									State
										.GetProvider(Handle_Number)
										.map(|Provider| Provider.Handle),

									Some(Handle_Number)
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
						let First = ProviderRegistration::default();

						let Second = ProviderRegistration::default();

						Run(async {
							First
								.RegisterProvider(5, Provider(5, "rust"))
								.await;

							assert_eq!(First.GetProviders().len(), 1);

							assert!(Second.GetProviders().is_empty());

							assert!(Second.GetProvider(5).is_none());

							assert!(
								Second
									.GetProvidersForLanguage("rust")
									.is_empty()
							);

							assert!(!Arc::ptr_eq(
								&First.LanguageProviders.Snapshot(),

								&Second.LanguageProviders.Snapshot()
							));

							assert!(Second.LanguageProviders.is_empty());
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorExtensionState"))]
	{
		Unsupported(
			"State::ProviderRegistration",

			"ProviderRegistration",

			"ReactorExtensionState",
		)
	}
}
