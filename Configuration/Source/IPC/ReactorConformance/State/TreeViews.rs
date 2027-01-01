//! # LibraryMountain::IPC::ReactorConformance::State::TreeViews: tree-view reactor checks
//!
//! ## Contract
//!
//! - With `ReactorSurfaceState`, exercises tree-view add/replace, detached
//!   reads, visibility flips, removal, clearing, clone sharing and in-actor
//!   `Update` through the real `TreeViews` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.
//! - Each check uses a fresh `TreeViews::default()` handle and check-specific
//!   view identifiers, so no state is shared between checks.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `TreeViews` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorSurfaceState")]
	{
		use std::sync::{
			Arc,
			atomic::{AtomicBool, Ordering},
		};

		use crate::{
			ApplicationState::{
				DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
				State::FeatureState::Surface::TreeViews::SurfaceTreeViews as TreeViews,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "TreeViews";

		let AddOrUpdate = "TreeViews::AddOrUpdate";

		let Get = "TreeViews::Get";

		let GetAll = "TreeViews::GetAll";

		let SetVisible = "TreeViews::SetVisible";

		let Remove = "TreeViews::Remove";

		let Clear = "TreeViews::Clear";

		let Update = "TreeViews::Update";

		let View = |Identifier:&str, Title:Option<&str>| {
			let mut View = TreeViewStateDTO::New(
				Identifier.to_string(),

				None,

				Some("cocoon-conformance".to_string()),

				false,

				false,

				false,
			)
			.expect("tree view DTO");

			View.Title = Title.map(str::to_string);

			View
		};

		Suite::new(
			"State::TreeViews",

			Family,

			vec![
				Verify(
					"adds-replaces-and-lists-views",

					AddOrUpdate,

					Family,

					|| {
						let State = TreeViews::default();

						Run(async {
							assert_eq!(State.Count(), 0);

							assert!(State.GetAll().is_empty());

							assert!(!State.Contains("tv.add.alpha"));

							for (Identifier, Title) in [
								("tv.add.alpha", "Alpha"),
								("tv.add.beta", "Beta"),
								("tv.add.gamma", "Gamma"),
							] {
								State
									.AddOrUpdate(
										Identifier.to_string(),

										View(Identifier, Some(Title)),
									)
									.await;
							}

							assert_eq!(State.Count(), 3);

							assert!(State.Contains("tv.add.alpha"));

							assert!(State.Contains("tv.add.beta"));

							assert!(State.Contains("tv.add.gamma"));

							assert!(!State.Contains("tv.add.missing"));

							let All = State.GetAll();

							assert_eq!(All.len(), 3);

							assert_eq!(
								All.get("tv.add.beta")
									.and_then(|View| View.Title.clone()),

								Some("Beta".to_string())
							);

							// `AddOrUpdate` replaces the whole row.
							State
								.AddOrUpdate(
									"tv.add.beta".to_string(),

									View("tv.add.beta", Some("Beta Renamed")),
								)
								.await;

							assert_eq!(State.Count(), 3);

							assert_eq!(
								State
									.Get("tv.add.beta")
									.and_then(|View| View.Title),

								Some("Beta Renamed".to_string())
							);

							// Previously published snapshots stay immutable.
							let Before = State.ActiveTreeViews.Snapshot();

							State
								.AddOrUpdate(
									"tv.add.beta".to_string(),

									View("tv.add.beta", Some("Beta Again")),
								)
								.await;

							assert_eq!(
								State
									.Get("tv.add.beta")
									.and_then(|View| View.Title),

								Some("Beta Again".to_string())
							);

							assert_eq!(
								Before
									.get("tv.add.beta")
									.and_then(|View| View.Title.clone()),

								Some("Beta Renamed".to_string())
							);
						});
					},
				),

				Verify(
					"get-returns-detached-clone-or-none",

					Get,

					Family,

					|| {
						let State = TreeViews::default();

						Run(async {
							assert!(State.Get("tv.get.missing").is_none());

							State
								.AddOrUpdate(
									"tv.get.alpha".to_string(),

									View("tv.get.alpha", Some("Alpha")),
								)
								.await;

							let Stored = State
								.Get("tv.get.alpha")
								.expect("stored tree view");

							assert_eq!(Stored.ViewIdentifier, "tv.get.alpha");

							assert_eq!(Stored.Title, Some("Alpha".to_string()));

							assert!(!Stored.IsVisible);

							// `Get` hands out a detached clone: mutating it
							// must not touch state.
							let mut Detached = State
								.Get("tv.get.alpha")
								.expect("stored tree view");

							Detached.Title = Some("Mutated".to_string());

							Detached.IsVisible = true;

							let Again = State
								.Get("tv.get.alpha")
								.expect("stored tree view");

							assert_eq!(Again.Title, Some("Alpha".to_string()));

							assert!(!Again.IsVisible);

							assert!(State.Get("tv.get.missing").is_none());
						});
					},
				),

				Verify(
					"get-all-count-and-contains-agree",

					GetAll,

					Family,

					|| {
						let State = TreeViews::default();

						Run(async {
							assert!(State.GetAll().is_empty());

							assert_eq!(State.Count(), 0);

							State
								.AddOrUpdate(
									"tv.all.alpha".to_string(),

									View("tv.all.alpha", Some("Alpha")),
								)
								.await;

							State
								.AddOrUpdate(
									"tv.all.beta".to_string(),

									View("tv.all.beta", Some("Beta")),
								)
								.await;

							let All = State.GetAll();

							assert_eq!(All.len(), State.Count());

							assert_eq!(State.Count(), 2);

							assert!(State.Contains("tv.all.alpha"));

							assert!(State.Contains("tv.all.beta"));

							assert!(!State.Contains("tv.all.gamma"));

							assert_eq!(
								All.get("tv.all.alpha")
									.and_then(|View| View.Title.clone()),

								Some("Alpha".to_string())
							);

							assert_eq!(
								All.get("tv.all.beta")
									.and_then(|View| View.Title.clone()),

								Some("Beta".to_string())
							);

							assert!(All.get("tv.all.gamma").is_none());

							// `GetAll` hands out detached clones: mutating the
							// map or a row must not touch state.
							let mut Detached = State.GetAll();

							Detached.remove("tv.all.alpha");

							if let Some(View) = Detached.get_mut("tv.all.beta")

							{
								View.Title = Some("Mutated".to_string());
							}

							assert_eq!(State.Count(), 2);

							assert!(State.Contains("tv.all.alpha"));

							assert_eq!(
								State
									.Get("tv.all.beta")
									.and_then(|View| View.Title),

								Some("Beta".to_string())
							);
						});
					},
				),

				Verify(
					"set-visible-flips-existing-only",

					SetVisible,

					Family,

					|| {
						let State = TreeViews::default();

						Run(async {
							State
								.AddOrUpdate(
									"tv.visible.alpha".to_string(),

									View("tv.visible.alpha", Some("Alpha")),
								)
								.await;

							assert_eq!(
								State
									.Get("tv.visible.alpha")
									.map(|View| View.IsVisible),

								Some(false)
							);

							State.SetVisible("tv.visible.alpha", true).await;

							assert_eq!(
								State
									.Get("tv.visible.alpha")
									.map(|View| View.IsVisible),

								Some(true)
							);

							State.SetVisible("tv.visible.alpha", false).await;

							assert_eq!(
								State
									.Get("tv.visible.alpha")
									.map(|View| View.IsVisible),

								Some(false)
							);

							State.SetVisible("tv.visible.alpha", true).await;

							assert_eq!(
								State
									.Get("tv.visible.alpha")
									.map(|View| View.IsVisible),

								Some(true)
							);

							// An absent id is a no-op and does not publish a
							// new snapshot.
							let Before = State.ActiveTreeViews.Snapshot();

							State.SetVisible("tv.visible.missing", true).await;

							assert!(!State.Contains("tv.visible.missing"));

							assert!(State.Get("tv.visible.missing").is_none());

							assert_eq!(State.Count(), 1);

							assert!(Arc::ptr_eq(
								&Before,

								&State.ActiveTreeViews.Snapshot()
							));

							// Existing ids publish a new snapshot and keep the
							// old one immutable.
							State.SetVisible("tv.visible.alpha", false).await;

							assert!(!Arc::ptr_eq(
								&Before,

								&State.ActiveTreeViews.Snapshot()
							));

							assert_eq!(
								Before
									.get("tv.visible.alpha")
									.map(|View| View.IsVisible),

								Some(true)
							);

							assert_eq!(
								State
									.Get("tv.visible.alpha")
									.map(|View| View.IsVisible),

								Some(false)
							);
						});
					},
				),

				Verify("remove-drops-only-target", Remove, Family, || {
					let State = TreeViews::default();

					Run(async {
						State
							.AddOrUpdate(
								"tv.remove.alpha".to_string(),

								View("tv.remove.alpha", Some("Alpha")),
							)
							.await;

						State
							.AddOrUpdate(
								"tv.remove.beta".to_string(),

								View("tv.remove.beta", Some("Beta")),
							)
							.await;

						State.Remove("tv.remove.missing").await;

						assert_eq!(State.Count(), 2);

						State.Remove("tv.remove.alpha").await;

						assert_eq!(State.Count(), 1);

						assert!(!State.Contains("tv.remove.alpha"));

						assert!(State.Get("tv.remove.alpha").is_none());

						assert_eq!(State.GetAll().len(), 1);

						assert_eq!(
							State
								.Get("tv.remove.beta")
								.and_then(|View| View.Title),

							Some("Beta".to_string())
						);
					});
				}),

				Verify(
					"clear-drops-every-view-and-clones-share",

					Clear,

					Family,

					|| {
						let State = TreeViews::default();

						Run(async {
							for Identifier in [
								"tv.clear.alpha",
								"tv.clear.beta",
								"tv.clear.gamma",
							] {
								State
									.AddOrUpdate(
										Identifier.to_string(),

										View(Identifier, Some(Identifier)),
									)
									.await;
							}

							let Clone = State.clone();

							assert_eq!(Clone.Count(), 3);

							State.Clear().await;

							assert_eq!(State.Count(), 0);

							assert!(State.GetAll().is_empty());

							assert!(!State.Contains("tv.clear.alpha"));

							assert!(!State.Contains("tv.clear.beta"));

							assert!(!State.Contains("tv.clear.gamma"));

							assert!(State.Get("tv.clear.alpha").is_none());

							assert_eq!(Clone.Count(), 0);

							assert!(Clone.GetAll().is_empty());

							// The handle remains usable after clearing.
							State
								.AddOrUpdate(
									"tv.clear.delta".to_string(),

									View("tv.clear.delta", Some("Delta")),
								)
								.await;

							assert_eq!(State.Count(), 1);

							assert_eq!(Clone.Count(), 1);

							assert_eq!(
								Clone
									.Get("tv.clear.delta")
									.and_then(|View| View.Title),

								Some("Delta".to_string())
							);
						});
					},
				),

				Verify(
					"update-runs-on-existing-and-reports-presence",

					Update,

					Family,

					|| {
						let State = TreeViews::default();

						Run(async {
							State
								.AddOrUpdate(
									"tv.update.explorer".to_string(),

									View("tv.update.explorer", None),
								)
								.await;

							let Before = State.ActiveTreeViews.Snapshot();

							assert!(
								State
									.Update(
										"tv.update.explorer",

										|Key, View| {
											assert_eq!(
												Key,

												"tv.update.explorer"
											);

											View.Title =
												Some("Explorer".to_string());

											View.Description =
												Some("Files".to_string());
										},
									)
									.await
							);

							let Updated = State
								.Get("tv.update.explorer")
								.expect("updated view");

							assert_eq!(
								Updated.Title,

								Some("Explorer".to_string())
							);

							assert_eq!(
								Updated.Description,

								Some("Files".to_string())
							);

							assert_eq!(
								Before
									.get("tv.update.explorer")
									.and_then(|View| View.Title.clone()),

								None
							);

							// An absent id is a no-op: the closure never runs
							// and no row appears.
							let Ran = Arc::new(AtomicBool::new(false));

							let RanInClosure = Arc::clone(&Ran);

							assert!(
								!State
									.Update(
										"tv.update.missing",

										move |_, View| {
											RanInClosure
												.store(true, Ordering::SeqCst);

											View.Title =
												Some("Created".to_string());
										},
									)
									.await
							);

							assert!(!Ran.load(Ordering::SeqCst));

							assert!(!State.Contains("tv.update.missing"));

							assert_eq!(State.Count(), 1);

							// DTO validation still applies inside the actor: an
							// oversized badge is refused and the previous value
							// stays stored.
							assert!(
								State
									.Update("tv.update.explorer", |_, View| {
										assert!(
											View.SetBadge("ok".to_string())
												.is_ok()
										);

										assert!(
											View.SetBadge("x".repeat(2_049))
												.is_err()
										);
									},)
									.await
							);

							assert_eq!(
								State
									.Get("tv.update.explorer")
									.and_then(|View| View.Badge),

								Some("ok".to_string())
							);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorSurfaceState"))]
	{
		Unsupported("State::TreeViews", "TreeViews", "ReactorSurfaceState")
	}
}
