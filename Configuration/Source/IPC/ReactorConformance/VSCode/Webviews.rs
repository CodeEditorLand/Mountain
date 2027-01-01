//! # LibraryMountain::IPC::ReactorConformance::VSCode::Webviews: VS Code webview panel, content and registration oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Webviews`.
//! - With `ReactorSurfaceState`, exercises the real `WebviewState` reactor
//!   tables and the `WebviewStateDTO` panel row against expectations taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/
//!   common/extHostWebviewPanels.ts` (`_webviewPanels` and `_serializers` maps,
//!   `createWebviewPanel`, title setter, view-state updates, dispose,
//!   serializer registration), `workbench/api/common/extHostWebview.ts` (`html`
//!   and `options` setters, `createNewWebview`/`deleteWebview`),
//!   `workbench/api/browser/mainThreadWebviewPanels.ts` (`$createWebviewPanel`,
//!   `$disposeWebview`, `$setTitle`, `$registerSerializer`,
//!   `$unregisterSerializer`), `workbench/api/common/extHostWebviewView.ts` and
//!   `workbench/api/browser/mainThreadWebviewViews.ts` (view-provider
//!   registration), `workbench/api/browser/mainThreadWebviews.ts` (`$setHtml`,
//!   `$setOptions`), `workbench/contrib/webview/browser/ webviewElement.ts`
//!   (`webview-ready` handshake), and the tests
//!   `workbench/api/test/browser/extHostWebview.test.ts` and
//!   `workbench/api/test/browser/mainThreadWebviewPanels.test.ts`, cited per
//!   check.
//! - Without `ReactorSurfaceState`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - VS Code rejects a second serializer for the same view type
//!   (`extHostWebviewPanels.ts:276-278`, `mainThreadWebviewPanels.ts:276-278`)
//!   and a second view provider for the same view type
//!   (`extHostWebviewView.ts:163-165`, `mainThreadWebviewViews.ts:61-63`),
//!   while Mountain's `RegisterSerializer`/`RegisterViewProvider` replace the
//!   existing row. Duplicate-key registration is therefore not asserted; the
//!   checks register distinct view types and assert lookup and removal.
//! - VS Code's `$unregisterSerializer`/`$unregisterWebviewViewProvider` throw
//!   for an absent view type (`mainThreadWebviewPanels.ts:348-352`,
//!   `mainThreadWebviewViews.ts:127-131`), while Mountain returns `None`. The
//!   checks assert `None` only as an idempotent-removal state invariant.
//! - Mountain's per-panel runtime bookkeeping (`WebviewRuntime`, `GetClusters`)
//!   is not a VS Code API surface; only the empty fresh state is asserted and
//!   runtime transitions are not.
//! - VS Code's `html` setter rewrites legacy `vscode-resource:` URIs
//!   (`extHostWebview.ts:101-111`) and its options handling fills default
//!   `localResourceRoots` from workspace folders and the extension location
//!   (`extHostWebview.test.ts:227-269`); Mountain stores HTML and options
//!   verbatim. The checks use plain HTML and explicit options.
//! - Mountain's `WebviewStateDTO` enforces byte caps on identifiers and the
//!   title; those caps are Mountain validation, not VS Code expectations, so
//!   they are not asserted.
//! - Each check uses a fresh `WebviewState::default()` and its own panel
//!   handles and registration keys.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::Webviews` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::Webviews";

	#[cfg(feature = "ReactorSurfaceState")]
	{
		use serde_json::json;

		use crate::{
			ApplicationState::{
				DTO::Surface::WebviewStateDTO::SurfaceWebviewStateDTO as WebviewStateDTO,
				State::FeatureState::Surface::Webviews::{
					WebviewProviderRegistration::WebviewsWebviewProviderRegistration as WebviewProviderRegistration,
					WebviewState::WebviewsWebviewState as WebviewsState,
				},
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Panels = "VSCode::Webviews::Panels";

		let Content = "VSCode::Webviews::Content";

		let mut Checks:Vec<Check> = Vec::new();

		let DefaultContent = || -> Common::Webview::DTO::WebviewDTORow {
			Common::Webview::DTO::WebviewDTORow {
				EnableCommandURIs:None,

				EnableScripts:Some(true),

				EnableForms:Some(false),

				PortMapping:None,

				LocalResourceRoots:Some(
					json!([{ "path": "/workspace", "scheme": "file" }]),
				),
			}
		};

		let Panel =
			|Handle:&str, ViewType:&str, Title:&str| -> WebviewStateDTO {
				WebviewStateDTO::New(
					Handle.to_string(),

					ViewType.to_string(),

					Title.to_string(),

					DefaultContent(),

					json!({
						"enableFindWidget": true,
						"retainContextWhenHidden": true
					}),

					"cocoon-main".to_string(),

					"publisher.extension".to_string(),
				)
				.expect("webview DTO")
			};

		let Registration = |Handle:u32,

		                    Options:Option<serde_json::Value>|
		 -> WebviewProviderRegistration {
			WebviewProviderRegistration {
				Handle,

				Sidecar:"cocoon-main".to_string(),

				Options,
			}
		};

		// Oracle: extHostWebviewPanels.ts:179-184 (`_webviewPanels` and
		// `_serializers` maps start empty), extHostWebview.ts:196 (`_webviews`
		// map starts empty), extHostWebviewView.ts:163-167 (`_viewProviders`
		// map starts empty) and mainThreadWebviewViews.ts:22-23 (the main
		// thread view and view-provider maps start empty). A fresh state has
		// no panels, HTML, runtime entries, clusters, view providers or
		// serializers.
		Checks.push(Verify(
			"empty-registry-has-no-panels-or-registrations",

			Panels,

			Family,

			|| {
				let State = WebviewsState::default();

				assert_eq!(State.Count(), 0);

				assert!(State.GetAll().is_empty());

				assert!(!State.Contains("handle-1"));

				assert!(State.Get("handle-1").is_none());

				assert!(State.GetHTML("handle-1").is_none());

				assert!(State.GetRuntime("handle-1").is_none());

				assert!(State.GetClusters().is_empty());

				assert_eq!(State.ViewProviderCount(), 0);

				assert_eq!(State.SerializerCount(), 0);

				assert!(State.GetViewProvider("view.alpha").is_none());

				assert!(State.GetSerializer("type.alpha").is_none());
			},
		));

		// Oracle: extHostWebviewPanels.ts:202-228 (`createWebviewPanel` mints
		// the handle, sends `$createWebviewPanel` with title, panel options and
		// webview content options, and creates the panel), :314-318
		// (`createNewWebviewPanel` stores the panel under its handle),
		// mainThreadWebviewPanels.ts:184-210 (`$createWebviewPanel` passes
		// title, options and content options to the workbench), :325-330
		// (`serializeWebviewPanelOptions` carries `enableFindWidget` and
		// `retainContextWhenHidden`), extHostWebview.ts:114-127 (`options`
		// setter forwards changed options with `$setOptions`) and
		// mainThreadWebviews.ts:59-64 (`$setOptions` replaces the content
		// options of the addressed existing webview). A new panel row keeps
		// handle, view type, title, sidecar/extension identity and both option
		// sets, starts inactive, hidden, not ready and with empty HTML, and
		// replacing the row updates its options without changing the handle or
		// title.
		Checks.push(Verify(
			"create-panel-stores-handle-view-type-title-and-options",

			Panels,

			Family,

			|| {
				let State = WebviewsState::default();

				Run(async {
					let mut Options = DefaultContent();

					Options.EnableCommandURIs = Some(true);

					let Created = WebviewStateDTO::New(
						"handle-1".to_string(),

						"land.webview".to_string(),

						"Panel One".to_string(),

						Options,

						json!({
							"enableFindWidget": true,
							"retainContextWhenHidden": true
						}),

						"cocoon-main".to_string(),

						"publisher.extension".to_string(),
					)
					.expect("webview DTO");

					State.AddOrUpdate("handle-1".to_string(), Created).await;

					assert_eq!(State.Count(), 1);

					assert!(State.Contains("handle-1"));

					let Stored = State.Get("handle-1").expect("stored panel");

					assert_eq!(Stored.Handle, "handle-1");

					assert_eq!(Stored.ViewType, "land.webview");

					assert_eq!(Stored.Title, "Panel One");

					assert_eq!(Stored.SideCarIdentifier, "cocoon-main");

					assert_eq!(
						Stored.ExtensionIdentifier,

						"publisher.extension"
					);

					assert_eq!(Stored.ContentOptions.EnableScripts, Some(true));

					assert_eq!(Stored.ContentOptions.EnableForms, Some(false));

					assert_eq!(
						Stored.ContentOptions.EnableCommandURIs,

						Some(true)
					);

					assert_eq!(
						Stored.PanelOptions["enableFindWidget"],

						json!(true)
					);

					assert_eq!(
						Stored.PanelOptions["retainContextWhenHidden"],

						json!(true)
					);

					assert!(!Stored.IsActive);

					assert!(!Stored.IsVisible);

					assert!(!Stored.Ready);

					assert_eq!(Stored.HTML, "");

					assert!(!Stored.IsDisplayed());

					let All = State.GetAll();

					assert_eq!(All.len(), 1);

					assert_eq!(
						All.get("handle-1")
							.map(|Webview| Webview.Title.as_str()),

						Some("Panel One")
					);

					// Replacing the row with changed content and panel options
					// keeps the same handle and title.
					let mut Updated = Stored;

					Updated.ContentOptions.EnableScripts = Some(false);

					Updated.PanelOptions = json!({
						"enableFindWidget": false,
						"retainContextWhenHidden": false
					});

					State.AddOrUpdate("handle-1".to_string(), Updated).await;

					assert_eq!(State.Count(), 1);

					let Updated = State.Get("handle-1").expect("updated panel");

					assert_eq!(Updated.Handle, "handle-1");

					assert_eq!(Updated.Title, "Panel One");

					assert_eq!(
						Updated.ContentOptions.EnableScripts,

						Some(false)
					);

					assert_eq!(
						Updated.PanelOptions["enableFindWidget"],

						json!(false)
					);

					assert_eq!(
						Updated.PanelOptions["retainContextWhenHidden"],

						json!(false)
					);

					assert!(State.Get("handle-missing").is_none());
				});
			},
		));

		// Oracle: extHostWebviewPanels.ts:314-322 (`createNewWebviewPanel`
		// sets the panel in `_webviewPanels` keyed by webview handle and
		// `getWebviewPanel(handle)` looks it up) and
		// mainThreadWebviews.ts:46-53 (each webview is registered under its own
		// handle). Several panels coexist under distinct handles, each lookup
		// returns its own row, and an unknown handle has none.
		Checks.push(Verify(
			"lookup-and-list-active-panels-by-handle",

			Panels,

			Family,

			|| {
				let State = WebviewsState::default();

				Run(async {
					for (Handle, Title) in [
						("handle-1", "First"),
						("handle-2", "Second"),
						("handle-3", "Third"),
					] {
						State
							.AddOrUpdate(
								Handle.to_string(),

								Panel(Handle, "land.webview", Title),
							)
							.await;
					}

					assert_eq!(State.Count(), 3);

					for (Handle, Title) in [
						("handle-1", "First"),
						("handle-2", "Second"),
						("handle-3", "Third"),
					] {
						assert!(State.Contains(Handle));

						assert_eq!(
							State.Get(Handle).map(|Webview| Webview.Title),

							Some(Title.to_string())
						);
					}

					assert!(!State.Contains("handle-4"));

					assert!(State.Get("handle-4").is_none());

					let All = State.GetAll();

					assert_eq!(All.len(), 3);

					for (Handle, Title) in [
						("handle-1", "First"),
						("handle-2", "Second"),
						("handle-3", "Third"),
					] {
						assert_eq!(
							All.get(Handle)
								.map(|Webview| Webview.Title.as_str()),

							Some(Title)
						);
					}
				});
			},
		));

		// Oracle: extHostWebviewPanels.ts:263-269 (`$onDidDisposeWebviewPanel`
		// disposes the panel for the handle and deletes only that handle from
		// `_webviewPanels` and `_webviews`) and mainThreadWebviewPanels.ts:
		// 212-218 (`$disposeWebview` disposes the addressed input and ignores
		// an unknown handle). Removing one panel leaves its sibling active.
		Checks.push(Verify(
			"remove-disposes-only-target-panel",

			Panels,

			Family,

			|| {
				let State = WebviewsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"handle-1".to_string(),

							Panel("handle-1", "land.webview", "First"),
						)
						.await;

					State
						.AddOrUpdate(
							"handle-2".to_string(),

							Panel("handle-2", "land.webview", "Second"),
						)
						.await;

					State.Remove("handle-1").await;

					assert!(!State.Contains("handle-1"));

					assert!(State.Get("handle-1").is_none());

					assert!(State.GetHTML("handle-1").is_none());

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State.Get("handle-2").map(|Webview| Webview.Title),

						Some("Second".to_string())
					);

					State.Remove("handle-missing").await;

					assert_eq!(State.Count(), 1);

					assert!(State.Contains("handle-2"));

					State.Remove("handle-2").await;

					assert_eq!(State.Count(), 0);

					assert!(State.GetAll().is_empty());
				});
			},
		));

		// Oracle: extHostWebviewPanels.ts:195-200 (disposing the ext host
		// panel registry disposes and clears every panel), :179-184 and
		// :285-288 (`_serializers` is a separate map cleared only by disposing
		// each registration), and extHostWebviewView.ts:163-176
		// (`_viewProviders` is a separate map cleared only by disposing each
		// registration). Clearing active panels empties the panel table and
		// leaves the view-provider and serializer tables intact.
		Checks.push(Verify(
			"clear-drops-active-panels-and-keeps-registrations",

			Panels,

			Family,

			|| {
				let State = WebviewsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"handle-1".to_string(),

							Panel("handle-1", "land.webview", "First"),
						)
						.await;

					State
						.AddOrUpdate(
							"handle-2".to_string(),

							Panel("handle-2", "land.webview", "Second"),
						)
						.await;

					State
						.RegisterViewProvider(
							"view.alpha".to_string(),

							Registration(
								7,

								Some(
									json!({ "retainContextWhenHidden": true }),
								),
							),
						)
						.await;

					State
						.RegisterSerializer(
							"type.alpha".to_string(),

							Registration(
								11,

								Some(
									json!({ "serializeBuffersForPostMessage": false }),
								),
							),
						)
						.await;

					assert_eq!(State.Count(), 2);

					assert_eq!(State.ViewProviderCount(), 1);

					assert_eq!(State.SerializerCount(), 1);

					State.Clear().await;

					assert_eq!(State.Count(), 0);

					assert!(State.GetAll().is_empty());

					assert!(!State.Contains("handle-1"));

					assert!(State.Get("handle-2").is_none());

					assert!(State.GetHTML("handle-1").is_none());

					assert_eq!(State.ViewProviderCount(), 1);

					assert_eq!(
						State
							.GetViewProvider("view.alpha")
							.map(|Provider| Provider.Handle),

						Some(7)
					);

					assert_eq!(State.SerializerCount(), 1);

					assert_eq!(
						State
							.GetSerializer("type.alpha")
							.map(|Serializer| Serializer.Handle),

						Some(11)
					);

					State
						.AddOrUpdate(
							"handle-3".to_string(),

							Panel("handle-3", "land.webview", "Third"),
						)
						.await;

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State.Get("handle-3").map(|Webview| Webview.Title),

						Some("Third".to_string())
					);
				});
			},
		));

		// Oracle: extHostWebview.ts:96-112 (`html` getter returns the last set
		// HTML; the setter stores the value and forwards `$setHtml` to the
		// main thread when it changed), :237-247 (`createNewWebview` stores the
		// webview by handle) and mainThreadWebviews.ts:55-57 (`$setHtml`
		// forwards to the webview for the handle and ignores an unknown
		// handle). HTML is stored per panel, a later write replaces it, and an
		// unknown handle is never created.
		Checks.push(Verify(
			"html-is-stored-and-reserved-on-panel",

			Content,

			Family,

			|| {
				let State = WebviewsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"handle-1".to_string(),

							Panel("handle-1", "land.webview", "First"),
						)
						.await;

					assert_eq!(State.GetHTML("handle-1"), Some(String::new()));

					assert!(
						State
							.SetHTML("handle-1", "<h1>Hello</h1>".to_string())
							.await
					);

					assert_eq!(
						State.GetHTML("handle-1"),

						Some("<h1>Hello</h1>".to_string())
					);

					assert_eq!(
						State.Get("handle-1").map(|Webview| Webview.HTML),

						Some("<h1>Hello</h1>".to_string())
					);

					assert!(
						State
							.SetHTML("handle-1", "<p>Replaced</p>".to_string())
							.await
					);

					assert_eq!(
						State.GetHTML("handle-1"),

						Some("<p>Replaced</p>".to_string())
					);

					assert!(
						!State
							.SetHTML(
								"handle-missing",

								"<p>Nope</p>".to_string()
							)
							.await
					);

					assert!(State.GetHTML("handle-missing").is_none());

					assert_eq!(State.Count(), 1);
				});
			},
		));

		// Oracle: extHostWebviewPanels.ts:133-154 (`active` and `visible` are
		// independent flags; `_updateViewState` replaces both from the new
		// state), :230-261 (`$onDidChangeWebviewPanelViewStates` applies
		// `active` and `visible` per handle), :88-99 (the title setter stores
		// the new title and forwards `$setTitle` when it changed),
		// mainThreadWebviewPanels.ts:220-222 (`$setTitle` updates the addressed
		// webview input),
		// workbench/contrib/webview/browser/webviewElement.ts:574-606 (the
		// `webview-ready` message moves the webview to the Ready state).
		// Focus and visibility are independent,
		// displayed means visible or focused, ready is set by the ready
		// handshake, and title/visibility updates apply only to present
		// handles.
		Checks.push(Verify(
			"focus-visibility-ready-and-title-updates",

			Content,

			Family,

			|| {
				let State = WebviewsState::default();

				Run(async {
					let mut Focused =
						Panel("handle-1", "land.webview", "First");

					assert!(!Focused.IsActive);

					assert!(!Focused.IsVisible);

					assert!(!Focused.Ready);

					assert!(!Focused.IsDisplayed());

					Focused.SetVisibility(true);

					assert!(Focused.IsVisible);

					assert!(!Focused.IsActive);

					assert!(Focused.IsDisplayed());

					Focused.SetFocus(true);

					assert!(Focused.IsActive);

					assert!(Focused.IsDisplayed());

					Focused.SetVisibility(false);

					assert!(!Focused.IsVisible);

					assert!(Focused.IsActive);

					assert!(Focused.IsDisplayed());

					Focused.SetFocus(false);

					assert!(!Focused.IsDisplayed());

					State.AddOrUpdate("handle-1".to_string(), Focused).await;

					assert!(State.MarkReady("handle-1").await);

					assert!(!State.MarkReady("handle-missing").await);

					State.SetVisible("handle-1", true).await;

					State
						.SetTitle("handle-1", "Renamed Panel".to_string())
						.await;

					State.SetVisible("handle-missing", true).await;

					State.SetTitle("handle-missing", "Ghost".to_string()).await;

					let Stored = State.Get("handle-1").expect("stored panel");

					assert_eq!(Stored.Title, "Renamed Panel");

					assert!(Stored.IsVisible);

					assert!(Stored.Ready);

					assert!(!Stored.IsActive);

					assert!(Stored.IsDisplayed());

					assert!(!State.Contains("handle-missing"));

					assert_eq!(State.Count(), 1);
				});
			},
		));

		// Oracle: extHostWebviewView.ts:155-177 (`registerWebviewViewProvider`
		// stores the provider under the view type, forwards
		// `retainContextWhenHidden`, and its disposable deletes the view type
		// and sends `$unregisterWebviewViewProvider`),
		// mainThreadWebviewViews.ts:56-125 (`_webviewViewProviders` is keyed by
		// view type), :127-133 (`$unregisterWebviewViewProvider` deletes and
		// disposes the addressed registration), extHostWebviewPanels.ts:
		// 271-289 (`registerWebviewPanelSerializer` stores the serializer under
		// the view type and its disposable deletes that view type),
		// mainThreadWebviewPanels.ts:275-280 (`_revivers` is keyed by view
		// type) and :348-354 (`$unregisterSerializer` deletes and disposes the
		// addressed reviver). The view-provider and serializer tables are
		// independent maps keyed by view id/view type; unregistering one key
		// removes only that row.
		Checks.push(Verify(
			"provider-and-serializer-registries-track-by-key",

			"VSCode::Webviews::Registrations",

			Family,

			|| {
				let State = WebviewsState::default();

				Run(async {
					assert_eq!(State.ViewProviderCount(), 0);

					assert_eq!(State.SerializerCount(), 0);

					State
						.RegisterViewProvider(
							"view.alpha".to_string(),

							Registration(
								7,

								Some(
									json!({ "retainContextWhenHidden": true }),
								),
							),
						)
						.await;

					State
						.RegisterViewProvider(
							"view.beta".to_string(),

							Registration(8, None),
						)
						.await;

					State
						.RegisterSerializer(
							"type.alpha".to_string(),

							Registration(
								11,

								Some(
									json!({ "serializeBuffersForPostMessage": false }),
								),
							),
						)
						.await;

					State
						.RegisterSerializer(
							"type.beta".to_string(),

							Registration(12, None),
						)
						.await;

					assert_eq!(State.ViewProviderCount(), 2);

					assert_eq!(State.SerializerCount(), 2);

					let Provider = State
						.GetViewProvider("view.alpha")
						.expect("alpha provider");

					assert_eq!(Provider.Handle, 7);

					assert_eq!(Provider.Sidecar, "cocoon-main");

					assert_eq!(
						Provider.Options,

						Some(json!({ "retainContextWhenHidden": true }))
					);

					assert_eq!(
						State
							.GetViewProvider("view.beta")
							.map(|Provider| Provider.Handle),

						Some(8)
					);

					assert!(State.GetViewProvider("view.missing").is_none());

					let Serializer = State
						.GetSerializer("type.alpha")
						.expect("alpha serializer");

					assert_eq!(Serializer.Handle, 11);

					assert_eq!(Serializer.Sidecar, "cocoon-main");

					assert_eq!(
						Serializer.Options,

						Some(
							json!({ "serializeBuffersForPostMessage": false })
						)
					);

					assert_eq!(
						State
							.GetSerializer("type.beta")
							.map(|Serializer| Serializer.Handle),

						Some(12)
					);

					assert!(State.GetSerializer("type.missing").is_none());

					// Removing one view provider leaves its sibling and both
					// serializers.
					let Removed = State
						.UnregisterViewProvider("view.alpha")
						.await
						.expect("removed alpha provider");

					assert_eq!(Removed.Handle, 7);

					assert_eq!(State.ViewProviderCount(), 1);

					assert!(State.GetViewProvider("view.alpha").is_none());

					assert_eq!(
						State
							.GetViewProvider("view.beta")
							.map(|Provider| Provider.Handle),

						Some(8)
					);

					assert_eq!(State.SerializerCount(), 2);

					assert!(
						State
							.UnregisterViewProvider("view.alpha")
							.await
							.is_none()
					);

					// Removing one serializer leaves its sibling and the
					// remaining view provider.
					let Removed = State
						.UnregisterSerializer("type.alpha")
						.await
						.expect("removed alpha serializer");

					assert_eq!(Removed.Handle, 11);

					assert_eq!(State.SerializerCount(), 1);

					assert!(State.GetSerializer("type.alpha").is_none());

					assert_eq!(
						State
							.GetSerializer("type.beta")
							.map(|Serializer| Serializer.Handle),

						Some(12)
					);

					assert_eq!(State.ViewProviderCount(), 1);

					assert!(
						State
							.UnregisterSerializer("type.alpha")
							.await
							.is_none()
					);
				});
			},
		));

		Suite::new("VSCode::Webviews", Family, Checks)
	}

	#[cfg(not(feature = "ReactorSurfaceState"))]
	{
		Suite::new(
			"VSCode::Webviews",

			Family,

			vec![Check::Unsupported(
				"VSCode::Webviews::Panels/feature-off",

				"VSCode::Webviews::Panels",

				Family,

				"ReactorSurfaceState not compiled: no webview state reactor is available to exercise",
			)],
		)
	}
}
