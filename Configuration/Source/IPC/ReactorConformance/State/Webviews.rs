//! # LibraryMountain::IPC::ReactorConformance::State::Webviews: webview-surface reactor checks
//!
//! ## Contract
//!
//! - With `ReactorSurfaceState`, exercises webview panel add/replace, detached
//!   reads, title/visibility/readiness/HTML updates, removal, clearing, view
//!   provider and panel serializer registration, per-panel runtime entries,
//!   runtime migration and cluster grouping through the real `WebviewState`
//!   handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.
//! - Each check uses a fresh `WebviewState::default()` handle and
//!   check-specific handles, view ids and view types, so no state is shared
//!   between checks.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Webviews` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorSurfaceState")]
	{
		use std::sync::{
			Arc,
			atomic::{AtomicBool, Ordering},
		};

		use crate::{
			ApplicationState::{
				DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
				State::FeatureState::Surface::Webviews::{
					WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
					WebviewRuntime::WebviewsWebviewRuntime as WebviewRuntime,
					WebviewState::WebviewsWebviewState as WebviewState,
				},
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Webviews";

		let AddOrUpdate = "Webviews::AddOrUpdate";

		let Get = "Webviews::Get";

		let GetAll = "Webviews::GetAll";

		let SetTitle = "Webviews::SetTitle";

		let SetVisible = "Webviews::SetVisible";

		let MarkReady = "Webviews::MarkReady";

		let SetHTML = "Webviews::SetHTML";

		let GetHTML = "Webviews::GetHTML";

		let Remove = "Webviews::Remove";

		let Clear = "Webviews::Clear";

		let RegisterViewProvider = "Webviews::RegisterViewProvider";

		let GetViewProvider = "Webviews::GetViewProvider";

		let UnregisterViewProvider = "Webviews::UnregisterViewProvider";

		let RegisterSerializer = "Webviews::RegisterSerializer";

		let GetSerializer = "Webviews::GetSerializer";

		let UnregisterSerializer = "Webviews::UnregisterSerializer";

		let SetRuntime = "Webviews::SetRuntime";

		let UpdateRuntime = "Webviews::UpdateRuntime";

		let RemoveRuntime = "Webviews::RemoveRuntime";

		let MigrateRuntime = "Webviews::MigrateRuntime";

		let GetRuntime = "Webviews::GetRuntime";

		let GetClusters = "Webviews::GetClusters";

		let Panel = |Handle:&str, ViewType:&str, ExtensionIdentifier:&str| {
			WebviewStateDTO::New(
				Handle.to_string(),

				ViewType.to_string(),

				format!("Panel {Handle}"),

				Common::Webview::DTO::WebviewDTORow {
					EnableCommandURIs:None,

					EnableScripts:None,

					EnableForms:None,

					PortMapping:None,

					LocalResourceRoots:None,
				},

				serde_json::json!({}),

				"cocoon-conformance".to_string(),

				ExtensionIdentifier.to_string(),
			)
			.expect("webview DTO")
		};

		let Registration = |Handle:u32, Options:Option<serde_json::Value>| {
			WebviewProviderRegistration {
				Handle,

				Sidecar:"cocoon-conformance".to_string(),

				Options,
			}
		};

		let RuntimeEntry = |Handle:&str| {
			WebviewRuntime { Handle:Handle.to_string(), ..Default::default() }
		};

		Suite::new(
			"State::Webviews",

			Family,

			vec![
				Verify(
					"adds-replaces-and-detaches-panels",

					AddOrUpdate,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert_eq!(State.Count(), 0);

							assert!(State.GetAll().is_empty());

							for Handle in
								["wv.add.alpha", "wv.add.beta", "wv.add.gamma"]
							{
								State
									.AddOrUpdate(
										Handle.to_string(),

										Panel(
											Handle,

											"land.panel",

											"publisher.alpha",
										),
									)
									.await;
							}

							assert_eq!(State.Count(), 3);

							assert!(State.Contains("wv.add.alpha"));

							assert!(State.Contains("wv.add.beta"));

							assert!(State.Contains("wv.add.gamma"));

							assert!(!State.Contains("wv.add.missing"));

							let All = State.GetAll();

							assert_eq!(All.len(), 3);

							assert_eq!(
								All.get("wv.add.beta")
									.map(|Webview| Webview.Title.clone()),

								Some("Panel wv.add.beta".to_string())
							);

							// `GetAll` hands out detached clones.
							let mut Detached = State.GetAll();

							if let Some(Webview) =
								Detached.get_mut("wv.add.alpha")

							{
								Webview.Title = "Mutated".to_string();
							}

							assert_eq!(
								State
									.Get("wv.add.alpha")
									.map(|Webview| Webview.Title),

								Some("Panel wv.add.alpha".to_string())
							);

							// `AddOrUpdate` replaces the whole panel row.
							let Before = State.Webviews.Snapshot();

							State
								.AddOrUpdate(
									"wv.add.beta".to_string(),

									Panel(
										"wv.add.beta",

										"land.other",

										"publisher.beta",
									),
								)
								.await;

							assert_eq!(State.Count(), 3);

							let Replaced = State
								.Get("wv.add.beta")
								.expect("replaced panel");

							assert_eq!(Replaced.ViewType, "land.other");

							assert_eq!(
								Replaced.ExtensionIdentifier,

								"publisher.beta"
							);

							assert_eq!(
								Before
									.ActiveWebviews
									.get("wv.add.beta")
									.map(|Webview| Webview.ViewType.clone()),

								Some("land.panel".to_string())
							);
						});
					},
				),

				Verify("get-returns-panel-or-none", Get, Family, || {
					let State = WebviewState::default();

					Run(async {
						assert!(State.Get("wv.get.missing").is_none());

						State
							.AddOrUpdate(
								"wv.get.alpha".to_string(),

								Panel(
									"wv.get.alpha",

									"land.panel",

									"publisher.alpha",
								),
							)
							.await;

						let Stored =
							State.Get("wv.get.alpha").expect("stored panel");

						assert_eq!(Stored.Handle, "wv.get.alpha");

						assert_eq!(Stored.ViewType, "land.panel");

						assert_eq!(Stored.Title, "Panel wv.get.alpha");

						assert!(!Stored.IsActive);

						assert!(!Stored.IsVisible);

						assert!(!Stored.Ready);

						assert_eq!(Stored.HTML, "");

						// `Get` hands out a detached clone.
						let mut Detached =
							State.Get("wv.get.alpha").expect("stored panel");

						Detached.Title = "Mutated".to_string();

						Detached.Ready = true;

						let Again =
							State.Get("wv.get.alpha").expect("stored panel");

						assert_eq!(Again.Title, "Panel wv.get.alpha");

						assert!(!Again.Ready);
					});
				}),

				Verify(
					"get-all-count-and-contains-agree",

					GetAll,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(State.GetAll().is_empty());

							assert_eq!(State.Count(), 0);

							State
								.AddOrUpdate(
									"wv.all.alpha".to_string(),

									Panel(
										"wv.all.alpha",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							State
								.AddOrUpdate(
									"wv.all.beta".to_string(),

									Panel(
										"wv.all.beta",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							let All = State.GetAll();

							assert_eq!(All.len(), State.Count());

							assert_eq!(State.Count(), 2);

							assert!(State.Contains("wv.all.alpha"));

							assert!(State.Contains("wv.all.beta"));

							assert!(!State.Contains("wv.all.gamma"));

							assert_eq!(
								All.get("wv.all.alpha")
									.map(|Webview| Webview.Title.clone()),

								Some("Panel wv.all.alpha".to_string())
							);

							// `GetAll` hands out detached clones.
							let mut Detached = State.GetAll();

							Detached.remove("wv.all.alpha");

							if let Some(Webview) =
								Detached.get_mut("wv.all.beta")

							{
								Webview.Title = "Mutated".to_string();
							}

							assert_eq!(State.Count(), 2);

							assert!(State.Contains("wv.all.alpha"));

							assert_eq!(
								State
									.Get("wv.all.beta")
									.map(|Webview| Webview.Title),

								Some("Panel wv.all.beta".to_string())
							);
						});
					},
				),

				Verify(
					"set-title-renames-existing-only",

					SetTitle,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							State
								.AddOrUpdate(
									"wv.title.alpha".to_string(),

									Panel(
										"wv.title.alpha",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							State
								.SetTitle(
									"wv.title.alpha",

									"Renamed".to_string(),
								)
								.await;

							assert_eq!(
								State
									.Get("wv.title.alpha")
									.map(|Webview| Webview.Title),

								Some("Renamed".to_string())
							);

							let Before = State.Webviews.Snapshot();

							State
								.SetTitle(
									"wv.title.missing",

									"Created?".to_string(),
								)
								.await;

							assert!(!State.Contains("wv.title.missing"));

							assert!(State.Get("wv.title.missing").is_none());

							assert_eq!(State.Count(), 1);

							assert!(Arc::ptr_eq(
								&Before,

								&State.Webviews.Snapshot()
							));

							// Renaming does not clear readiness or HTML.
							assert!(State.MarkReady("wv.title.alpha").await);

							assert!(
								State
									.SetHTML(
										"wv.title.alpha",

										"<p>title</p>".to_string(),
									)
									.await
							);

							State
								.SetTitle(
									"wv.title.alpha",

									"Renamed Again".to_string(),
								)
								.await;

							let Updated = State
								.Get("wv.title.alpha")
								.expect("renamed panel");

							assert_eq!(Updated.Title, "Renamed Again");

							assert!(Updated.Ready);

							assert_eq!(Updated.HTML, "<p>title</p>");
						});
					},
				),

				Verify(
					"set-visible-flips-existing-only",

					SetVisible,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							State
								.AddOrUpdate(
									"wv.visible.alpha".to_string(),

									Panel(
										"wv.visible.alpha",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							assert_eq!(
								State
									.Get("wv.visible.alpha")
									.map(|Webview| Webview.IsVisible),

								Some(false)
							);

							State.SetVisible("wv.visible.alpha", true).await;

							assert_eq!(
								State
									.Get("wv.visible.alpha")
									.map(|Webview| Webview.IsVisible),

								Some(true)
							);

							State.SetVisible("wv.visible.alpha", false).await;

							assert_eq!(
								State
									.Get("wv.visible.alpha")
									.map(|Webview| Webview.IsVisible),

								Some(false)
							);

							let Before = State.Webviews.Snapshot();

							State.SetVisible("wv.visible.missing", true).await;

							assert!(!State.Contains("wv.visible.missing"));

							assert_eq!(State.Count(), 1);

							assert!(Arc::ptr_eq(
								&Before,

								&State.Webviews.Snapshot()
							));

							State.SetVisible("wv.visible.alpha", true).await;

							assert!(!Arc::ptr_eq(
								&Before,

								&State.Webviews.Snapshot()
							));

							assert_eq!(
								Before
									.ActiveWebviews
									.get("wv.visible.alpha")
									.map(|Webview| Webview.IsVisible),

								Some(false)
							);

							assert_eq!(
								State
									.Get("wv.visible.alpha")
									.map(|Webview| Webview.IsVisible),

								Some(true)
							);
						});
					},
				),

				Verify(
					"mark-ready-reports-presence",

					MarkReady,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(!State.MarkReady("wv.ready.missing").await);

							State
								.AddOrUpdate(
									"wv.ready.alpha".to_string(),

									Panel(
										"wv.ready.alpha",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							let Before = State.Webviews.Snapshot();

							assert_eq!(
								State
									.Get("wv.ready.alpha")
									.map(|Webview| Webview.Ready),

								Some(false)
							);

							assert!(State.MarkReady("wv.ready.alpha").await);

							assert_eq!(
								State
									.Get("wv.ready.alpha")
									.map(|Webview| Webview.Ready),

								Some(true)
							);

							assert_eq!(
								Before
									.ActiveWebviews
									.get("wv.ready.alpha")
									.map(|Webview| Webview.Ready),

								Some(false)
							);

							// Marking an already-ready panel still reports
							// presence.
							assert!(State.MarkReady("wv.ready.alpha").await);

							assert_eq!(
								State
									.Get("wv.ready.alpha")
									.map(|Webview| Webview.Ready),

								Some(true)
							);

							let BeforeMissing = State.Webviews.Snapshot();

							assert!(!State.MarkReady("wv.ready.missing").await);

							assert!(Arc::ptr_eq(
								&BeforeMissing,

								&State.Webviews.Snapshot()
							));

							assert_eq!(State.Count(), 1);
						});
					},
				),

				Verify(
					"set-html-updates-existing-only",

					SetHTML,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(
								!State
									.SetHTML(
										"wv.sethtml.missing",

										"<p>missing</p>".to_string(),
									)
									.await
							);

							assert!(!State.Contains("wv.sethtml.missing"));

							State
								.AddOrUpdate(
									"wv.sethtml.alpha".to_string(),

									Panel(
										"wv.sethtml.alpha",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							assert_eq!(
								State.GetHTML("wv.sethtml.alpha"),

								Some(String::new())
							);

							let Before = State.Webviews.Snapshot();

							assert!(
								State
									.SetHTML(
										"wv.sethtml.alpha",

										"<p>first</p>".to_string(),
									)
									.await
							);

							assert_eq!(
								State.GetHTML("wv.sethtml.alpha"),

								Some("<p>first</p>".to_string())
							);

							assert_eq!(
								Before
									.ActiveWebviews
									.get("wv.sethtml.alpha")
									.map(|Webview| Webview.HTML.clone()),

								Some(String::new())
							);

							// Overwriting replaces the stored HTML.
							assert!(
								State
									.SetHTML(
										"wv.sethtml.alpha",

										"<p>second</p>".to_string(),
									)
									.await
							);

							assert_eq!(
								State.GetHTML("wv.sethtml.alpha"),

								Some("<p>second</p>".to_string())
							);

							let BeforeMissing = State.Webviews.Snapshot();

							assert!(
								!State
									.SetHTML(
										"wv.sethtml.missing",

										"<p>missing</p>".to_string(),
									)
									.await
							);

							assert!(Arc::ptr_eq(
								&BeforeMissing,

								&State.Webviews.Snapshot()
							));

							assert_eq!(State.Count(), 1);
						});
					},
				),

				Verify(
					"get-html-reads-latest-or-none",

					GetHTML,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert_eq!(
								State.GetHTML("wv.gethtml.missing"),

								None
							);

							State
								.AddOrUpdate(
									"wv.gethtml.alpha".to_string(),

									Panel(
										"wv.gethtml.alpha",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							assert_eq!(
								State.GetHTML("wv.gethtml.alpha"),

								Some(String::new())
							);

							assert!(
								State
									.SetHTML(
										"wv.gethtml.alpha",

										"<h1>hello</h1>".to_string(),
									)
									.await
							);

							assert_eq!(
								State.GetHTML("wv.gethtml.alpha"),

								Some("<h1>hello</h1>".to_string())
							);

							assert!(State.MarkReady("wv.gethtml.alpha").await);

							assert_eq!(
								State.GetHTML("wv.gethtml.alpha"),

								Some("<h1>hello</h1>".to_string())
							);

							State.Remove("wv.gethtml.alpha").await;

							assert_eq!(State.GetHTML("wv.gethtml.alpha"), None);
						});
					},
				),

				Verify("remove-drops-only-target", Remove, Family, || {
					let State = WebviewState::default();

					Run(async {
						State
							.AddOrUpdate(
								"wv.remove.alpha".to_string(),

								Panel(
									"wv.remove.alpha",

									"land.panel",

									"publisher.alpha",
								),
							)
							.await;

						State
							.AddOrUpdate(
								"wv.remove.beta".to_string(),

								Panel(
									"wv.remove.beta",

									"land.panel",

									"publisher.alpha",
								),
							)
							.await;

						State.Remove("wv.remove.missing").await;

						assert_eq!(State.Count(), 2);

						State.Remove("wv.remove.alpha").await;

						assert_eq!(State.Count(), 1);

						assert!(!State.Contains("wv.remove.alpha"));

						assert!(State.Get("wv.remove.alpha").is_none());

						assert_eq!(State.GetAll().len(), 1);

						assert_eq!(
							State
								.Get("wv.remove.beta")
								.map(|Webview| Webview.Title),

							Some("Panel wv.remove.beta".to_string())
						);
					});
				}),

				Verify(
					"clear-drops-panels-but-keeps-registrations-and-runtime",

					Clear,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							State
								.AddOrUpdate(
									"wv.clear.alpha".to_string(),

									Panel(
										"wv.clear.alpha",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							State
								.AddOrUpdate(
									"wv.clear.beta".to_string(),

									Panel(
										"wv.clear.beta",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							State
								.RegisterViewProvider(
									"view.wv.clear".to_string(),

									Registration(1, None),
								)
								.await;

							State
								.RegisterSerializer(
									"type.wv.clear".to_string(),

									Registration(2, None),
								)
								.await;

							State
								.SetRuntime(
									"wv.clear.alpha".to_string(),

									RuntimeEntry("wv.clear.alpha"),
								)
								.await;

							let Clone = State.clone();

							assert_eq!(Clone.Count(), 2);

							State.Clear().await;

							assert_eq!(State.Count(), 0);

							assert!(State.GetAll().is_empty());

							assert!(!State.Contains("wv.clear.alpha"));

							assert!(!State.Contains("wv.clear.beta"));

							assert!(State.Get("wv.clear.alpha").is_none());

							assert_eq!(Clone.Count(), 0);

							assert!(Clone.GetAll().is_empty());

							// Registrations and runtime entries survive a panel
							// clear.
							assert_eq!(State.ViewProviderCount(), 1);

							assert_eq!(
								State
									.GetViewProvider("view.wv.clear")
									.map(|Provider| Provider.Handle),

								Some(1)
							);

							assert_eq!(State.SerializerCount(), 1);

							assert_eq!(
								State
									.GetSerializer("type.wv.clear")
									.map(|Serializer| Serializer.Handle),

								Some(2)
							);

							assert!(
								State.GetRuntime("wv.clear.alpha").is_some()
							);

							// The handle remains usable after clearing.
							State
								.AddOrUpdate(
									"wv.clear.gamma".to_string(),

									Panel(
										"wv.clear.gamma",

										"land.panel",

										"publisher.alpha",
									),
								)
								.await;

							assert_eq!(State.Count(), 1);

							assert_eq!(Clone.Count(), 1);
						});
					},
				),

				Verify(
					"register-view-provider-replaces-by-view-id",

					RegisterViewProvider,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert_eq!(State.ViewProviderCount(), 0);

							assert_eq!(State.SerializerCount(), 0);

							assert!(
								State
									.GetViewProvider("view.wv.provider.alpha")
									.is_none()
							);

							State
								.RegisterViewProvider(
									"view.wv.provider.alpha".to_string(),

									Registration(
										7,

										Some(serde_json::json!({
											"retainContext": true
										})),
									),
								)
								.await;

							assert_eq!(State.ViewProviderCount(), 1);

							assert_eq!(State.SerializerCount(), 0);

							let Stored = State
								.GetViewProvider("view.wv.provider.alpha")
								.expect("view provider");

							assert_eq!(Stored.Handle, 7);

							assert_eq!(Stored.Sidecar, "cocoon-conformance");

							assert_eq!(
								Stored.Options,

								Some(serde_json::json!({
									"retainContext": true
								}))
							);

							let Before = State.Webviews.Snapshot();

							State
								.RegisterViewProvider(
									"view.wv.provider.alpha".to_string(),

									Registration(9, None),
								)
								.await;

							assert_eq!(State.ViewProviderCount(), 1);

							assert_eq!(
								State
									.GetViewProvider("view.wv.provider.alpha")
									.map(|Provider| Provider.Handle),

								Some(9)
							);

							assert_eq!(
								State
									.GetViewProvider("view.wv.provider.alpha")
									.and_then(|Provider| Provider.Options),

								None
							);

							assert_eq!(
								Before
									.ViewProviders
									.get("view.wv.provider.alpha")
									.map(|Registration| Registration.Handle),

								Some(7)
							);

							State
								.RegisterViewProvider(
									"view.wv.provider.beta".to_string(),

									Registration(11, None),
								)
								.await;

							assert_eq!(State.ViewProviderCount(), 2);

							assert_eq!(State.SerializerCount(), 0);
						});
					},
				),

				Verify(
					"get-view-provider-returns-registration-or-none",

					GetViewProvider,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(
								State
									.GetViewProvider(
										"view.wv.getprovider.missing"
									)
									.is_none()
							);

							State
								.RegisterViewProvider(
									"view.wv.getprovider.alpha".to_string(),

									Registration(
										3,

										Some(serde_json::json!({
											"priority": 2
										})),
									),
								)
								.await;

							State
								.RegisterViewProvider(
									"view.wv.getprovider.beta".to_string(),

									Registration(4, None),
								)
								.await;

							let Alpha = State
								.GetViewProvider("view.wv.getprovider.alpha")
								.expect("alpha provider");

							assert_eq!(Alpha.Handle, 3);

							assert_eq!(Alpha.Sidecar, "cocoon-conformance");

							assert_eq!(
								Alpha.Options,

								Some(serde_json::json!({
									"priority": 2
								}))
							);

							let Beta = State
								.GetViewProvider("view.wv.getprovider.beta")
								.expect("beta provider");

							assert_eq!(Beta.Handle, 4);

							assert_eq!(Beta.Options, None);

							assert!(
								State
									.GetViewProvider(
										"view.wv.getprovider.missing"
									)
									.is_none()
							);
						});
					},
				),

				Verify(
					"unregister-view-provider-removes-and-returns",

					UnregisterViewProvider,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(
								State
									.UnregisterViewProvider(
										"view.wv.unprovider.missing"
									)
									.await
									.is_none()
							);

							State
								.RegisterViewProvider(
									"view.wv.unprovider.alpha".to_string(),

									Registration(
										5,

										Some(serde_json::json!({
											"retainContext": false
										})),
									),
								)
								.await;

							State
								.RegisterViewProvider(
									"view.wv.unprovider.beta".to_string(),

									Registration(6, None),
								)
								.await;

							let Removed = State
								.UnregisterViewProvider(
									"view.wv.unprovider.alpha",
								)
								.await
								.expect("removed provider");

							assert_eq!(Removed.Handle, 5);

							assert_eq!(Removed.Sidecar, "cocoon-conformance");

							assert_eq!(
								Removed.Options,

								Some(serde_json::json!({
									"retainContext": false
								}))
							);

							assert_eq!(State.ViewProviderCount(), 1);

							assert!(
								State
									.GetViewProvider("view.wv.unprovider.alpha")
									.is_none()
							);

							assert_eq!(
								State
									.GetViewProvider("view.wv.unprovider.beta")
									.map(|Provider| Provider.Handle),

								Some(6)
							);

							assert!(
								State
									.UnregisterViewProvider(
										"view.wv.unprovider.alpha"
									)
									.await
									.is_none()
							);

							assert!(
								State
									.UnregisterViewProvider(
										"view.wv.unprovider.missing"
									)
									.await
									.is_none()
							);

							assert_eq!(State.ViewProviderCount(), 1);

							let Last = State
								.UnregisterViewProvider(
									"view.wv.unprovider.beta",
								)
								.await
								.expect("last provider");

							assert_eq!(Last.Handle, 6);

							assert_eq!(State.ViewProviderCount(), 0);
						});
					},
				),

				Verify(
					"register-serializer-replaces-by-view-type",

					RegisterSerializer,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert_eq!(State.SerializerCount(), 0);

							State
								.RegisterSerializer(
									"type.wv.serializer.alpha".to_string(),

									Registration(
										11,

										Some(serde_json::json!({
											"priority": 1
										})),
									),
								)
								.await;

							assert_eq!(State.SerializerCount(), 1);

							assert_eq!(State.ViewProviderCount(), 0);

							let Stored = State
								.GetSerializer("type.wv.serializer.alpha")
								.expect("serializer");

							assert_eq!(Stored.Handle, 11);

							assert_eq!(Stored.Sidecar, "cocoon-conformance");

							assert_eq!(
								Stored.Options,

								Some(serde_json::json!({
									"priority": 1
								}))
							);

							let Before = State.Webviews.Snapshot();

							State
								.RegisterSerializer(
									"type.wv.serializer.alpha".to_string(),

									Registration(13, None),
								)
								.await;

							assert_eq!(State.SerializerCount(), 1);

							assert_eq!(
								State
									.GetSerializer("type.wv.serializer.alpha")
									.map(|Serializer| Serializer.Handle),

								Some(13)
							);

							assert_eq!(
								State
									.GetSerializer("type.wv.serializer.alpha")
									.and_then(|Serializer| Serializer.Options),

								None
							);

							assert_eq!(
								Before
									.Serializers
									.get("type.wv.serializer.alpha")
									.map(|Registration| Registration.Handle),

								Some(11)
							);

							State
								.RegisterSerializer(
									"type.wv.serializer.beta".to_string(),

									Registration(15, None),
								)
								.await;

							assert_eq!(State.SerializerCount(), 2);

							assert_eq!(State.ViewProviderCount(), 0);
						});
					},
				),

				Verify(
					"get-serializer-returns-registration-or-none",

					GetSerializer,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(
								State
									.GetSerializer(
										"type.wv.getserializer.missing"
									)
									.is_none()
							);

							State
								.RegisterSerializer(
									"type.wv.getserializer.alpha".to_string(),

									Registration(
										17,

										Some(serde_json::json!({
											"priority": 3
										})),
									),
								)
								.await;

							let Stored = State
								.GetSerializer("type.wv.getserializer.alpha")
								.expect("serializer");

							assert_eq!(Stored.Handle, 17);

							assert_eq!(
								Stored.Options,

								Some(serde_json::json!({
									"priority": 3
								}))
							);

							assert!(
								State
									.GetSerializer(
										"type.wv.getserializer.missing"
									)
									.is_none()
							);
						});
					},
				),

				Verify(
					"unregister-serializer-removes-and-returns",

					UnregisterSerializer,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(
								State
									.UnregisterSerializer(
										"type.wv.unserializer.missing"
									)
									.await
									.is_none()
							);

							State
								.RegisterSerializer(
									"type.wv.unserializer.alpha".to_string(),

									Registration(
										19,

										Some(serde_json::json!({
											"priority": 4
										})),
									),
								)
								.await;

							State
								.RegisterSerializer(
									"type.wv.unserializer.beta".to_string(),

									Registration(21, None),
								)
								.await;

							let Removed = State
								.UnregisterSerializer(
									"type.wv.unserializer.alpha",
								)
								.await
								.expect("removed serializer");

							assert_eq!(Removed.Handle, 19);

							assert_eq!(
								Removed.Options,

								Some(serde_json::json!({
									"priority": 4
								}))
							);

							assert_eq!(State.SerializerCount(), 1);

							assert!(
								State
									.GetSerializer("type.wv.unserializer.alpha")
									.is_none()
							);

							assert_eq!(
								State
									.GetSerializer("type.wv.unserializer.beta")
									.map(|Serializer| Serializer.Handle),

								Some(21)
							);

							assert!(
								State
									.UnregisterSerializer(
										"type.wv.unserializer.alpha"
									)
									.await
									.is_none()
							);

							assert!(
								State
									.UnregisterSerializer(
										"type.wv.unserializer.missing"
									)
									.await
									.is_none()
							);

							assert_eq!(State.SerializerCount(), 1);

							let Last = State
								.UnregisterSerializer(
									"type.wv.unserializer.beta",
								)
								.await
								.expect("last serializer");

							assert_eq!(Last.Handle, 21);

							assert_eq!(State.SerializerCount(), 0);
						});
					},
				),

				Verify("set-runtime-stores-entry", SetRuntime, Family, || {
					let State = WebviewState::default();

					Run(async {
						assert!(State.GetRuntime("wv.setruntime.h1").is_none());

						State
							.SetRuntime(
								"wv.setruntime.h1".to_string(),

								RuntimeEntry("wv.setruntime.h1"),
							)
							.await;

						let Stored = State
							.GetRuntime("wv.setruntime.h1")
							.expect("runtime entry");

						assert_eq!(Stored.Handle, "wv.setruntime.h1");

						assert!(!Stored.Paused);

						assert!(!Stored.Offline);

						assert_eq!(Stored.Cluster, None);

						assert!(Stored.CustomProtocols.is_empty());

						let Replaced = WebviewRuntime {
							Handle:"wv.setruntime.h1".to_string(),

							Paused:true,

							Offline:true,

							Cluster:Some("explicit".to_string()),

							CustomProtocols:vec!["land".to_string()],

							..Default::default()
						};

						let Before = State.Webviews.Snapshot();

						State
							.SetRuntime(
								"wv.setruntime.h1".to_string(),

								Replaced,
							)
							.await;

						let Current = State
							.GetRuntime("wv.setruntime.h1")
							.expect("replaced runtime");

						assert!(Current.Paused);

						assert!(Current.Offline);

						assert_eq!(
							Current.Cluster,

							Some("explicit".to_string())
						);

						assert_eq!(
							Current.CustomProtocols,

							vec!["land".to_string()]
						);

						assert_eq!(
							Before
								.Runtime
								.get("wv.setruntime.h1")
								.map(|Runtime| Runtime.Paused),

							Some(false)
						);

						State
							.SetRuntime(
								"wv.setruntime.h2".to_string(),

								RuntimeEntry("wv.setruntime.h2"),
							)
							.await;

						assert!(State.GetRuntime("wv.setruntime.h2").is_some());

						assert!(State.GetRuntime("wv.setruntime.h1").is_some());
					});
				}),

				Verify(
					"update-runtime-mutates-existing-only",

					UpdateRuntime,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							State
								.SetRuntime(
									"wv.updateruntime.h1".to_string(),

									RuntimeEntry("wv.updateruntime.h1"),
								)
								.await;

							let Before = State.Webviews.Snapshot();

							assert!(
								State
									.UpdateRuntime(
										"wv.updateruntime.h1",

										|Runtime| {
											Runtime.Paused = true;

											Runtime
												.Performance
												.MessagesReceived = Runtime
												.Performance
												.MessagesReceived
												.saturating_add(1);

											Runtime
												.Performance
												.LastActivityAtMs = 123;
										},
									)
									.await
							);

							let Updated = State
								.GetRuntime("wv.updateruntime.h1")
								.expect("updated runtime");

							assert!(Updated.Paused);

							assert_eq!(Updated.Performance.MessagesReceived, 1);

							assert_eq!(
								Updated.Performance.LastActivityAtMs,

								123
							);

							assert_eq!(
								Before
									.Runtime
									.get("wv.updateruntime.h1")
									.map(|Runtime| Runtime.Paused),

								Some(false)
							);

							let Ran = Arc::new(AtomicBool::new(false));

							let RanInClosure = Arc::clone(&Ran);

							let BeforeMissing = State.Webviews.Snapshot();

							assert!(
								!State
									.UpdateRuntime(
										"wv.updateruntime.missing",

										move |Runtime| {
											RanInClosure
												.store(true, Ordering::SeqCst);

											Runtime.Paused = true;
										},
									)
									.await
							);

							assert!(!Ran.load(Ordering::SeqCst));

							assert!(
								State
									.GetRuntime("wv.updateruntime.missing")
									.is_none()
							);

							assert!(Arc::ptr_eq(
								&BeforeMissing,

								&State.Webviews.Snapshot()
							));
						});
					},
				),

				Verify(
					"remove-runtime-returns-and-drops-entry",

					RemoveRuntime,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(
								State
									.RemoveRuntime("wv.removeruntime.h1")
									.await
									.is_none()
							);

							State
								.SetRuntime(
									"wv.removeruntime.h1".to_string(),

									RuntimeEntry("wv.removeruntime.h1"),
								)
								.await;

							assert!(
								State
									.UpdateRuntime(
										"wv.removeruntime.h1",

										|Runtime| {
											Runtime.Paused = true;
										},
									)
									.await
							);

							let Removed = State
								.RemoveRuntime("wv.removeruntime.h1")
								.await
								.expect("removed runtime");

							assert_eq!(Removed.Handle, "wv.removeruntime.h1");

							assert!(Removed.Paused);

							assert!(
								State
									.GetRuntime("wv.removeruntime.h1")
									.is_none()
							);

							assert!(
								State
									.RemoveRuntime("wv.removeruntime.h1")
									.await
									.is_none()
							);

							assert!(
								State
									.RemoveRuntime("wv.removeruntime.missing")
									.await
									.is_none()
							);
						});
					},
				),

				Verify(
					"migrate-runtime-rewrites-handle-and-keeps-fields",

					MigrateRuntime,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(
								!State
									.MigrateRuntime(
										"wv.migrate.missing",

										"wv.migrate.target",
									)
									.await
							);

							State
								.SetRuntime(
									"wv.migrate.old".to_string(),

									RuntimeEntry("wv.migrate.old"),
								)
								.await;

							assert!(
								State
									.UpdateRuntime(
										"wv.migrate.old",

										|Runtime| {
											Runtime.Cluster =
												Some("alpha".to_string());

											Runtime
												.Performance
												.MessagesPosted = 5;
										},
									)
									.await
							);

							assert!(
								State
									.MigrateRuntime(
										"wv.migrate.old",

										"wv.migrate.new",
									)
									.await
							);

							assert!(
								State.GetRuntime("wv.migrate.old").is_none()
							);

							let Migrated = State
								.GetRuntime("wv.migrate.new")
								.expect("migrated runtime");

							assert_eq!(Migrated.Handle, "wv.migrate.new");

							assert_eq!(
								Migrated.Cluster,

								Some("alpha".to_string())
							);

							assert_eq!(Migrated.Performance.MessagesPosted, 5);

							assert!(
								!State
									.MigrateRuntime(
										"wv.migrate.old",

										"wv.migrate.new",
									)
									.await
							);

							// Same-handle migration keeps the entry with its
							// rewritten handle.
							State
								.SetRuntime(
									"wv.migrate.same".to_string(),

									RuntimeEntry("wv.migrate.same"),
								)
								.await;

							assert!(
								State
									.MigrateRuntime(
										"wv.migrate.same",

										"wv.migrate.same",
									)
									.await
							);

							assert_eq!(
								State
									.GetRuntime("wv.migrate.same")
									.map(|Runtime| Runtime.Handle),

								Some("wv.migrate.same".to_string())
							);

							// Migrating onto an existing destination replaces
							// its entry.
							State
								.SetRuntime(
									"wv.migrate.src".to_string(),

									RuntimeEntry("wv.migrate.src"),
								)
								.await;

							State
								.SetRuntime(
									"wv.migrate.dst".to_string(),

									RuntimeEntry("wv.migrate.dst"),
								)
								.await;

							assert!(
								State
									.UpdateRuntime(
										"wv.migrate.src",

										|Runtime| {
											Runtime.Offline = true;
										},
									)
									.await
							);

							assert!(
								State
									.MigrateRuntime(
										"wv.migrate.src",

										"wv.migrate.dst",
									)
									.await
							);

							assert!(
								State.GetRuntime("wv.migrate.src").is_none()
							);

							let Replaced = State
								.GetRuntime("wv.migrate.dst")
								.expect("destination runtime");

							assert_eq!(Replaced.Handle, "wv.migrate.dst");

							assert!(Replaced.Offline);
						});
					},
				),

				Verify(
					"get-runtime-returns-entry-or-none",

					GetRuntime,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(
								State
									.GetRuntime("wv.getruntime.missing")
									.is_none()
							);

							State
								.SetRuntime(
									"wv.getruntime.h1".to_string(),

									RuntimeEntry("wv.getruntime.h1"),
								)
								.await;

							let Stored = State
								.GetRuntime("wv.getruntime.h1")
								.expect("runtime entry");

							assert_eq!(Stored.Handle, "wv.getruntime.h1");

							// `GetRuntime` hands out a detached clone.
							let mut Detached = State
								.GetRuntime("wv.getruntime.h1")
								.expect("runtime entry");

							Detached.Paused = true;

							Detached.Cluster = Some("mutated".to_string());

							let Again = State
								.GetRuntime("wv.getruntime.h1")
								.expect("runtime entry");

							assert!(!Again.Paused);

							assert_eq!(Again.Cluster, None);

							State.RemoveRuntime("wv.getruntime.h1").await;

							assert!(
								State.GetRuntime("wv.getruntime.h1").is_none()
							);
						});
					},
				),

				Verify(
					"clusters-group-by-explicit-or-extension-view-type",

					GetClusters,

					Family,

					|| {
						let State = WebviewState::default();

						Run(async {
							assert!(State.GetClusters().is_empty());

							for Handle in ["wv.clusters.p1", "wv.clusters.p2"] {
								State
									.AddOrUpdate(
										Handle.to_string(),

										Panel(Handle, "type.a", "ext.one"),
									)
									.await;
							}

							for Handle in [
								"wv.clusters.p3",
								"wv.clusters.p4",
								"wv.clusters.p5",
							] {
								State
									.AddOrUpdate(
										Handle.to_string(),

										Panel(Handle, "type.b", "ext.two"),
									)
									.await;
							}

							State
								.SetRuntime(
									"wv.clusters.p3".to_string(),

									RuntimeEntry("wv.clusters.p3"),
								)
								.await;

							assert!(
								State
									.UpdateRuntime(
										"wv.clusters.p3",

										|Runtime| {
											Runtime.Cluster =
												Some("explicit".to_string());
										},
									)
									.await
							);

							State
								.SetRuntime(
									"wv.clusters.p4".to_string(),

									RuntimeEntry("wv.clusters.p4"),
								)
								.await;

							assert!(
								State
									.UpdateRuntime(
										"wv.clusters.p4",

										|Runtime| {
											Runtime.Cluster = None;
										},
									)
									.await
							);

							let Clusters = State.GetClusters();

							assert_eq!(Clusters.len(), 3);

							assert_eq!(
								Clusters.get("ext.one::type.a"),

								Some(&vec![
									"wv.clusters.p1".to_string(),

									"wv.clusters.p2".to_string()
								])
							);

							assert_eq!(
								Clusters.get("explicit"),

								Some(&vec!["wv.clusters.p3".to_string()])
							);

							assert_eq!(
								Clusters.get("ext.two::type.b"),

								Some(&vec![
									"wv.clusters.p4".to_string(),

									"wv.clusters.p5".to_string()
								])
							);

							// Clearing active panels empties the clusters but
							// keeps runtime entries.
							State.Clear().await;

							assert!(State.GetClusters().is_empty());

							assert!(
								State.GetRuntime("wv.clusters.p3").is_some()
							);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorSurfaceState"))]
	{
		Unsupported("State::Webviews", "Webviews", "ReactorSurfaceState")
	}
}
