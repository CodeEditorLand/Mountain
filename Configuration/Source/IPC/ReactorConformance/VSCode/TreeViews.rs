//! # LibraryMountain::IPC::ReactorConformance::VSCode::TreeViews: VS Code tree-view registration and visibility oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::TreeViews`.
//! - With `ReactorSurfaceState`, exercises the real `TreeViews` reactor-backed
//!   registry and the `TreeViewStateDTO` view row against expectations taken
//!   from `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/
//!   extHostTreeViews.ts` (`_treeViews` map keyed by view id, `createTreeView`
//!   proxy options, `$setVisible`, title/description/message/ badge setters),
//!   `workbench/api/browser/mainThreadTreeViews.ts`
//!   (`$registerTreeViewDataProvider`, `$disposeTree`, `$setMessage`,
//!   `$setTitle`, `$setBadge`, visibility forwarding) and
//!   `workbench/api/test/browser/extHostTreeViews.test.ts` (view creation and
//!   dispose/re-register), cited per check.
//! - Without `ReactorSurfaceState`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - VS Code keeps per-item tree nodes (handles, children, collapsible and
//!   selection state, checkboxes) in the extension-host `ExtHostTreeView` and
//!   the main-thread `TreeViewDataProvider`. Mountain's registry row now holds
//!   the view's static options, provider/sidecar identity, text fields,
//!   visibility, per-item checkbox state, per-item expansion state and the
//!   ordered selection; tree item children/handles, active-item focus,
//!   reveal/refresh event payloads and scroll/column state remain owned by the
//!   stock renderer and extension host and are not asserted.
//! - VS Code's `ExtHostTreeViews.$setVisible` throws `NoTreeViewError` for an
//!   unknown view id when `isVisible` is true (`extHostTreeViews.ts:287-296`)
//!   and `$setExpanded`/`$changeCheckboxState` throw for unknown ids;
//!   Mountain's state-level `SetVisible`, `SetExpanded`, `SetSelection` and
//!   `Update` remain no-ops for an absent id (asserted as a state invariant:
//!   an absent id never creates a row), while the host-boundary
//!   `TreeViewProvider` helpers and the `tree:hasResolve` /
//!   `tree:checkboxChanged` IPC handlers refuse unknown ids with
//!   `TreeViewProviderNotFound`.
//! - Mountain's `TreeViewStateDTO` enforces byte caps on the view identifier,
//!   sidecar identifier, title, description, message and badge. Those caps are
//!   Mountain validation, not VS Code expectations, so they are not asserted.
//! - Each check uses a fresh `TreeViews::default()` and its own view ids.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::TreeViews` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::TreeViews";

	#[cfg(feature = "ReactorSurfaceState")]
	{
		use crate::{
			ApplicationState::{
				DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
				State::FeatureState::Surface::TreeViews::SurfaceTreeViews as TreeViewsState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Registry = "VSCode::TreeViews::Registry";

		let Presentation = "VSCode::TreeViews::Presentation";

		let mut Checks:Vec<Check> = Vec::new();

		let TreeView = |Identifier:&str| -> TreeViewStateDTO {
			TreeViewStateDTO::New(
				Identifier.to_string(),

				None,

				Some("cocoon-main".to_string()),

				false,

				false,

				false,
			)
			.expect("tree view DTO")
		};

		// Oracle: extHostTreeViews.ts:56 (`_treeViews` is a map keyed by view
		// id and starts empty), :158-160 (dispose deletes the id from that
		// map) and mainThreadTreeViews.ts:144 (`$disposeTree` deletes and
		// disposes the data provider for the id). A fresh registry therefore
		// has no views, no rows and no entry for a missing view id.
		Checks.push(Verify(
			"empty-registry-has-no-views",

			Registry,

			Family,

			|| {
				let State = TreeViewsState::default();

				assert_eq!(State.Count(), 0);

				assert!(State.GetAll().is_empty());

				assert!(!State.Contains("workbench.view.explorer"));

				assert!(State.Get("workbench.view.explorer").is_none());
			},
		));

		// Oracle: extHostTreeViews.ts:90-100 (`createTreeView` derives
		// `canSelectMany`, `hasHandleDrag` and `hasHandleDrop` from the
		// options and registers the view with `$registerTreeViewDataProvider`)
		// and mainThreadTreeViews.ts:46-68 (the main thread stores the data
		// provider under the view id and applies those options to the viewer).
		// A freshly registered proxy view carries its id, sidecar identity and
		// options, starts hidden with no title/description/message/badge and
		// has no resolve support.
		Checks.push(Verify(
			"register-proxy-views-with-options",

			Registry,

			Family,

			|| {
				let State = TreeViewsState::default();

				Run(async {
					let Explorer = TreeViewStateDTO::New(
						"workbench.view.explorer".to_string(),

						None,

						Some("cocoon-main".to_string()),

						true,

						true,

						false,
					)
					.expect("explorer DTO");

					let Outline = TreeViewStateDTO::New(
						"workbench.view.outline".to_string(),

						None,

						Some("cocoon-main".to_string()),

						false,

						false,

						true,
					)
					.expect("outline DTO");

					State
						.AddOrUpdate(
							"workbench.view.explorer".to_string(),

							Explorer,
						)
						.await;

					State
						.AddOrUpdate(
							"workbench.view.outline".to_string(),

							Outline,
						)
						.await;

					assert_eq!(State.Count(), 2);

					assert!(State.Contains("workbench.view.explorer"));

					assert!(State.Contains("workbench.view.outline"));

					assert!(!State.Contains("workbench.view.search"));

					let Stored = State
						.Get("workbench.view.explorer")
						.expect("explorer view");

					assert_eq!(
						Stored.ViewIdentifier,

						"workbench.view.explorer"
					);

					assert_eq!(
						Stored.SideCarIdentifier,

						Some("cocoon-main".to_string())
					);

					assert!(Stored.CanSelectMany);

					assert!(Stored.HasHandleDrag);

					assert!(!Stored.HasHandleDrop);

					assert!(!Stored.IsVisible);

					assert!(Stored.Title.is_none());

					assert!(Stored.Description.is_none());

					assert!(Stored.Message.is_none());

					assert!(Stored.Badge.is_none());

					assert!(!Stored.HasResolve);

					assert!(Stored.IsProxy());

					assert!(!Stored.IsNative());

					let Outline = State
						.Get("workbench.view.outline")
						.expect("outline view");

					assert_eq!(
						Outline.SideCarIdentifier,

						Some("cocoon-main".to_string())
					);

					assert!(!Outline.CanSelectMany);

					assert!(!Outline.HasHandleDrag);

					assert!(Outline.HasHandleDrop);

					let All = State.GetAll();

					assert_eq!(All.len(), 2);

					assert_eq!(
						All.get("workbench.view.explorer")
							.map(|View| View.ViewIdentifier.as_str()),

						Some("workbench.view.explorer")
					);

					assert_eq!(
						All.get("workbench.view.outline")
							.map(|View| View.ViewIdentifier.as_str()),

						Some("workbench.view.outline")
					);

					assert!(State.Get("workbench.view.search").is_none());
				});
			},
		));

		// Oracle: extHostTreeViews.ts:306-310 (`_createExtHostTreeView` stores
		// the view with `_treeViews.set(id, treeView)`, replacing any previous
		// entry for the same id) and :152-165 (disposing the replaced view does
		// not notify the main thread because the map no longer holds it);
		// extHostTreeViews.test.ts:722-744 ("dispose and re-register tree
		// view" - the re-registered view works with the same id).
		// Re-registering an existing id therefore replaces its row in place and
		// leaves the count unchanged.
		Checks.push(Verify(
			"duplicate-registration-replaces-existing-view",

			Registry,

			Family,

			|| {
				let State = TreeViewsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"workbench.view.explorer".to_string(),

							TreeView("workbench.view.explorer"),
						)
						.await;

					let mut Replaced = TreeViewStateDTO::New(
						"workbench.view.explorer".to_string(),

						None,

						Some("cocoon-main".to_string()),

						true,

						false,

						false,
					)
					.expect("replacement DTO");

					Replaced.Title = Some("Explorer (Reopened)".to_string());

					Replaced.IsVisible = true;

					State
						.AddOrUpdate(
							"workbench.view.explorer".to_string(),

							Replaced,
						)
						.await;

					assert_eq!(State.Count(), 1);

					let Stored = State
						.Get("workbench.view.explorer")
						.expect("replaced view");

					assert_eq!(
						Stored.Title,

						Some("Explorer (Reopened)".to_string())
					);

					assert!(Stored.CanSelectMany);

					assert!(!Stored.HasHandleDrag);

					assert!(Stored.IsVisible);

					assert!(Stored.IsProxy());

					assert_eq!(State.GetAll().len(), 1);
				});
			},
		));

		// Oracle: extHostTreeViews.ts:158-160 (disposing a view deletes its id
		// from `_treeViews` and sends `$disposeTree(viewId)` only for that
		// view) and mainThreadTreeViews.ts:136-145 (`$disposeTree` clears the
		// drag controller and data provider for the id and leaves other views
		// untouched).
		Checks.push(Verify(
			"remove-view-keeps-siblings",

			Registry,

			Family,

			|| {
				let State = TreeViewsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"workbench.view.explorer".to_string(),

							TreeView("workbench.view.explorer"),
						)
						.await;

					State
						.AddOrUpdate(
							"workbench.view.outline".to_string(),

							TreeView("workbench.view.outline"),
						)
						.await;

					State.Remove("workbench.view.explorer").await;

					assert!(!State.Contains("workbench.view.explorer"));

					assert!(State.Get("workbench.view.explorer").is_none());

					assert_eq!(State.Count(), 1);

					assert_eq!(
						State
							.Get("workbench.view.outline")
							.map(|View| View.ViewIdentifier),

						Some("workbench.view.outline".to_string())
					);

					// Removing an absent id never creates or drops another
					// row.
					State.Remove("workbench.view.search").await;

					assert_eq!(State.Count(), 1);

					assert!(State.Contains("workbench.view.outline"));

					State.Remove("workbench.view.outline").await;

					assert_eq!(State.Count(), 0);

					assert!(State.GetAll().is_empty());
				});
			},
		));

		// Oracle: extHostTreeViews.ts:158-160 and mainThreadTreeViews.ts:144
		// (each view registration is removed from the ext host map and the main
		// thread data-provider map when disposed). Clearing every view drops
		// all rows, and a later registration starts from the empty registry.
		Checks.push(Verify("clear-drops-all-views", Registry, Family, || {
			let State = TreeViewsState::default();

			Run(async {
				for Identifier in [
					"workbench.view.explorer",
					"workbench.view.outline",
					"workbench.view.search",
				] {
					State
						.AddOrUpdate(
							Identifier.to_string(),

							TreeView(Identifier),
						)
						.await;
				}

				assert_eq!(State.Count(), 3);

				State.Clear().await;

				assert_eq!(State.Count(), 0);

				assert!(State.GetAll().is_empty());

				assert!(!State.Contains("workbench.view.explorer"));

				assert!(State.Get("workbench.view.outline").is_none());

				assert!(State.Get("workbench.view.search").is_none());

				State
					.AddOrUpdate(
						"workbench.view.explorer".to_string(),

						TreeView("workbench.view.explorer"),
					)
					.await;

				assert_eq!(State.Count(), 1);

				assert_eq!(
					State
						.Get("workbench.view.explorer")
						.map(|View| View.ViewIdentifier),

					Some("workbench.view.explorer".to_string())
				);
			});
		}));

		// Oracle: mainThreadTreeViews.ts:68 (on registration the main thread
		// reports the viewer's current visibility with
		// `$setVisible(treeViewId, viewer.visible)`), :206 (the viewer's
		// `onDidChangeVisibility` event is forwarded as `$setVisible`) and
		// extHostTreeViews.ts:287-296 (`$setVisible` updates the addressed
		// tree view). Visibility is per view: flipping one view leaves its
		// sibling hidden.
		Checks.push(Verify(
			"set-visible-updates-existing-view-only",

			"VSCode::TreeViews::Visibility",

			Family,

			|| {
				let State = TreeViewsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"workbench.view.explorer".to_string(),

							TreeView("workbench.view.explorer"),
						)
						.await;

					State
						.AddOrUpdate(
							"workbench.view.outline".to_string(),

							TreeView("workbench.view.outline"),
						)
						.await;

					assert_eq!(
						State
							.Get("workbench.view.explorer")
							.map(|View| View.IsVisible),

						Some(false)
					);

					assert_eq!(
						State
							.Get("workbench.view.outline")
							.map(|View| View.IsVisible),

						Some(false)
					);

					State.SetVisible("workbench.view.explorer", true).await;

					assert_eq!(
						State
							.Get("workbench.view.explorer")
							.map(|View| View.IsVisible),

						Some(true)
					);

					assert_eq!(
						State
							.Get("workbench.view.outline")
							.map(|View| View.IsVisible),

						Some(false)
					);

					assert_eq!(
						State
							.GetAll()
							.get("workbench.view.explorer")
							.map(|View| View.IsVisible),

						Some(true)
					);

					State.SetVisible("workbench.view.explorer", false).await;

					assert_eq!(
						State
							.Get("workbench.view.explorer")
							.map(|View| View.IsVisible),

						Some(false)
					);

					// An absent id is never created by a visibility update.
					State.SetVisible("workbench.view.search", true).await;

					assert!(!State.Contains("workbench.view.search"));

					assert_eq!(State.Count(), 2);
				});
			},
		));

		// Oracle: extHostTreeViews.ts:550-593 (`message`, `title`,
		// `description` and `badge` setters keep the value and forward it to
		// the main thread) and mainThreadTreeViews.ts:100-126 (`$setMessage`,
		// `$setTitle` sets both title and description, `$setBadge` apply it to
		// the viewer). The four presentation fields therefore round-trip
		// through the registry unchanged.
		Checks.push(Verify(
			"text-fields-persist-through-registry",

			Presentation,

			Family,

			|| {
				let State = TreeViewsState::default();

				Run(async {
					let mut Explorer = TreeView("workbench.view.explorer");

					assert!(Explorer.Title.is_none());

					assert!(Explorer.Description.is_none());

					assert!(Explorer.Message.is_none());

					assert!(Explorer.Badge.is_none());

					Explorer
						.SetTitle("Explorer".to_string())
						.expect("set title");

					Explorer
						.SetDescription("Workspace".to_string())
						.expect("set description");

					Explorer
						.SetMessage("No folder open".to_string())
						.expect("set message");

					Explorer.SetBadge("3".to_string()).expect("set badge");

					assert_eq!(Explorer.Title, Some("Explorer".to_string()));

					assert_eq!(
						Explorer.Description,

						Some("Workspace".to_string())
					);

					assert_eq!(
						Explorer.Message,

						Some("No folder open".to_string())
					);

					assert_eq!(Explorer.Badge, Some("3".to_string()));

					State
						.AddOrUpdate(
							"workbench.view.explorer".to_string(),

							Explorer,
						)
						.await;

					let Stored = State
						.Get("workbench.view.explorer")
						.expect("stored view");

					assert_eq!(Stored.Title, Some("Explorer".to_string()));

					assert_eq!(
						Stored.Description,

						Some("Workspace".to_string())
					);

					assert_eq!(
						Stored.Message,

						Some("No folder open".to_string())
					);

					assert_eq!(Stored.Badge, Some("3".to_string()));
				});
			},
		));

		// Oracle: mainThreadTreeViews.ts:88-98 (`$refresh` looks up the viewer
		// and its data provider and returns immediately when either is
		// missing; an existing viewer's items are refreshed) and
		// extHostTreeViews.ts:442-467 (the refresh pipeline updates the
		// existing view's nodes). Updating an existing view applies the
		// partial change and reports that the view existed; an absent id never
		// runs the mutation and never creates a row.
		Checks.push(Verify(
			"update-refreshes-only-an-existing-view",

			Presentation,

			Family,

			|| {
				let State = TreeViewsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"workbench.view.explorer".to_string(),

							TreeView("workbench.view.explorer"),
						)
						.await;

					assert!(
						State
							.Update(
								"workbench.view.explorer",

								|Identifier, View| {
									assert_eq!(
										Identifier,

										"workbench.view.explorer"
									);

									View.Title =
										Some("Explorer Updated".to_string());

									View.Description =
										Some("Folder".to_string());
								},
							)
							.await
					);

					let Refreshed = State
						.Get("workbench.view.explorer")
						.expect("refreshed view");

					assert_eq!(
						Refreshed.Title,

						Some("Explorer Updated".to_string())
					);

					assert_eq!(
						Refreshed.Description,

						Some("Folder".to_string())
					);

					assert!(Refreshed.IsProxy());

					assert_eq!(State.Count(), 1);

					let Ran = std::sync::Arc::new(
						std::sync::atomic::AtomicBool::new(false),
					);

					let UpdateRan = std::sync::Arc::clone(&Ran);

					assert!(
						!State
							.Update("workbench.view.missing", move |_, View| {
								UpdateRan.store(
									true,

									std::sync::atomic::Ordering::SeqCst,
								);

								View.Title =
									Some("Should Not Exist".to_string());
							})
							.await
					);

					assert!(!Ran.load(std::sync::atomic::Ordering::SeqCst));

					assert!(!State.Contains("workbench.view.missing"));

					assert_eq!(State.Count(), 1);
				});
			},
		));

		// Oracle: extHostTreeViews.ts:271-285 (`$setExpanded` records per-item
		// expansion and `$setSelectionAndFocus` replaces the ordered selected
		// handles) and :298-304 (`$changeCheckboxState` records per-item
		// checkbox state). Mountain's TreeViewStateDTO owns per-item
		// CheckboxStates, ExpandedNodes and SelectedHandles; the state methods
		// update an existing view only.
		Checks.push(Verify(
			"per-item-expansion-and-selection-state",

			"VSCode::TreeViews::Items",

			Family,

			|| {
				let State = TreeViewsState::default();

				Run(async {
					State
						.AddOrUpdate(
							"workbench.view.explorer".to_string(),

							TreeView("workbench.view.explorer"),
						)
						.await;

					State
						.SetExpanded(
							"workbench.view.explorer",

							"item-a",

							true,
						)
						.await;

					State
						.SetExpanded(
							"workbench.view.explorer",

							"item-b",

							false,
						)
						.await;

					State
						.SetSelection(
							"workbench.view.explorer",

							vec![
								"item-a".to_string(),

								"item-b".to_string(),
							],
						)
						.await;

					let Stored = State
						.Get("workbench.view.explorer")
						.expect("stored view");

					assert_eq!(
						Stored.ExpandedNodes.get("item-a"),

						Some(&true)
					);

					assert_eq!(
						Stored.ExpandedNodes.get("item-b"),

						Some(&false)
					);

					assert_eq!(
						*Stored.SelectedHandles,
						vec![
							"item-a".to_string(),

							"item-b".to_string()
						]
					);

					// Per-item state updates never create an absent view.
					State
						.SetExpanded(
							"workbench.view.missing",

							"item-a",

							true,
						)
						.await;

					State
						.SetSelection(
							"workbench.view.missing",

							vec!["item-a".to_string()],
						)
						.await;

					assert!(!State.Contains("workbench.view.missing"));

					assert_eq!(State.Count(), 1);
				});
			},
		));

		// Descriptor coverage: every tree:* IPC/handler row, Handler/treeView,
		// the createTreeView Surface row and the TreeView Service row are
		// attributed to TreeView with the Mountain owner/native implementation;
		// the capability query projects canonical Container<SurfaceKind> rows
		// and their Link<Owns> ownership edges.
		Checks.push(Verify(
			"descriptor-capability-coverage",

			"VSCode::TreeViews::Descriptor",

			Family,

			|| {
				let Rows =
					crate::Surface::Projection::Capability::Rows("TreeView");

				assert!(!Rows.is_empty());

				assert!(Rows.iter().any(|Row| {
					Row.Body.Family == "Service" && Row.Body.Member == "TreeView"
				}));

				assert!(Rows.iter().any(|Row| {
					Row.Body.Shape == "IPC" && Row.Body.Member == "tree:getChildren"
				}));

				assert!(Rows.iter().any(|Row| {
					Row.Body.Family == "Surface" && Row.Body.Member.contains("createTreeView")
				}));

				for Row in &Rows {
					if Row.Body.Shape == "IPC" || Row.Body.Shape == "Handler" {
						assert_eq!(Row.Body.Capability, "TreeView");

						assert_eq!(Row.Body.Owner, "Mountain");

						assert_eq!(Row.Body.Tier, "Mountain");

						assert_eq!(
							Row.Body.Implementation,

							Common::Surface::State::Implementation::Enum::Native
						);

						assert!(
							Row.Body.State
								>= Common::Surface::State::Lifecycle::Enum::Implemented
						);
					}
				}

				let Count =
					crate::Surface::Projection::Capability::Validate("TreeView")
						.expect("capability rows validate");

				assert_eq!(Count, Rows.len());

				let Graph =
					crate::Surface::Projection::Capability::Graph("TreeView");

				assert_eq!(
					Graph
						.Containers
						.iter()
						.filter(|Each| matches!(
							Each,

							Common::Notice::ContainerRef::Resolved(_, TypeTag)
								if TypeTag.as_str() == "SurfaceDescriptor"
						))
						.count(),

					Rows.len()
				);

				assert!(!Graph.Links.is_empty());

				Graph.Validate().expect("capability container graph validates");

				assert!(Graph.Is_Acyclic());

				assert_eq!(
					crate::Surface::Projection::Capability::Instances("TreeView")
						.len(),

					Rows.len()
				);

				let _ =
					crate::Surface::Projection::Capability::Measurement("TreeView");
			},
		));

		Suite::new("VSCode::TreeViews", Family, Checks)
	}

	#[cfg(not(feature = "ReactorSurfaceState"))]
	{
		Suite::new(
			"VSCode::TreeViews",

			Family,

			vec![Check::Unsupported(
				"VSCode::TreeViews::Registry/feature-off",

				"VSCode::TreeViews::Registry",

				Family,

				"ReactorSurfaceState not compiled: no tree-view state reactor is available to exercise",
			)],
		)
	}
}
