//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::Test: restore re-entrancy test
//!
//! ## Contract
//!
//! - `restore_tree_view_survives_a_listener_that_reenters_the_guard`: asserts
//!   `RestoreTreeViewStateWith::Fn` completes when its emit callback re-reads
//!   the tree-view map and that the restored fields are stored (default mode).
//! - `restore_tree_view_survives_a_listener_that_reenters_the_snapshot`:
//!   asserts the same re-entrancy contract under `ReactorSurfaceState`, where
//!   the emit runs after the reactor has replied and no guard is held.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// Asserts `RestoreTreeViewState_With` completes when its emit callback
/// re-reads the tree-view map and that the restored fields are stored.
#[cfg(not(feature = "ReactorSurfaceState"))]
#[tokio::test]
async fn restore_tree_view_survives_a_listener_that_reenters_the_guard() {

	// Upper bound on the restore call; a guard held across `emit` would hang
	// instead of failing the suite.
	const Bound:Duration = Duration::from_secs(2);

	let View = TreeViewStateDTO::New(
		"explorer".to_string(),

		None,

		None,

		false,

		false,

		false,
	)
	.expect("tree view DTO");

	let Views:TreeViewsState = Arc::new(BBTreeMap::new());

	let _ = Views.insert("explorer".to_string(), View);

	let Observer = Arc::clone(&Views);

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	std::thread::spawn(move || {
		let ListenerViews = Arc::clone(&Views);

		let Result = RestoreTreeViewState_With(
			&Views,

			"explorer",

			&json!({ "Description": "Files", "Title": "Explorer" }),

			|_Event, _Payload:Value| {
				let _ = ListenerViews.contains_key("explorer");

				Ok(())
			},
		);

		let _ = Sender.send(Result.is_ok());
	});

	assert!(
		tokio::time::timeout(Bound, Receiver)
			.await
			.expect("restore held ActiveTreeViews across emit")
			.expect("restore thread panicked")
	);

	assert_eq!(
		Observer
			.read("explorer", |_, View| View.Title.clone())
			.flatten()
			.as_deref(),

		Some("Explorer")
	);

	assert_eq!(
		Observer
			.read("explorer", |_, View| View.Description.clone())
			.flatten()
			.as_deref(),

		Some("Files")
	);
}

/// Asserts the feature-on restore completes when its emit callback re-reads
/// the tree views through the reactor handle and that the restored fields are
/// stored in the published snapshot.
#[cfg(feature = "ReactorSurfaceState")]
#[tokio::test]
async fn restore_tree_view_survives_a_listener_that_reenters_the_snapshot() {

	let View = TreeViewStateDTO::New(
		"explorer".to_string(),

		None,

		None,

		false,

		false,

		false,
	)
	.expect("tree view DTO");

	let State = TreeViews::default();

	State.AddOrUpdate("explorer".to_string(), View).await;

	let Result = RestoreTreeViewState_With(
		&State,

		"explorer",

		&json!({ "Description": "Files", "Title": "Explorer" }),

		|_Event, _Payload:Value| {
			// A listener may re-read the state after the restore emit.
			let _ = State.Contains("explorer");

			let _ = State.Get("explorer");

			Ok(())
		},
	)
	.await;

	assert!(Result.is_ok(), "restore failed: {:?}", Result.err());

	let Restored = State.Get("explorer").expect("restored tree view");

	assert_eq!(Restored.Title.as_deref(), Some("Explorer"));

	assert_eq!(Restored.Description.as_deref(), Some("Files"));
}

#[cfg(not(feature = "ReactorSurfaceState"))]
use std::{sync::Arc, time::Duration};

#[cfg(not(feature = "ReactorSurfaceState"))]
use bbtree::BBTreeMap;

use serde_json::{Value, json};

#[cfg(not(feature = "ReactorSurfaceState"))]
use super::{
	RestoreTreeViewStateWith::Fn as RestoreTreeViewState_With,
	TreeViewsState::StatePersistenceTreeViewsState as TreeViewsState,
};

#[cfg(feature = "ReactorSurfaceState")]
use super::RestoreTreeViewStateWith::Fn as RestoreTreeViewState_With;

#[cfg(feature = "ReactorSurfaceState")]
use crate::ApplicationState::State::FeatureState::Surface::TreeViews::SurfaceTreeViews as TreeViews;

use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO;
