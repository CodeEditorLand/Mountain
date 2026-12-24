//! # LibraryMountain::Environment::Interface::TreeViewProvider::StatePersistence::Test: restore re-entrancy test
//!
//! ## Contract
//!
//! - `restore_tree_view_survives_a_listener_that_reenters_the_guard`: asserts
//!   `RestoreTreeViewStateWith::Fn` completes when its emit callback re-reads
//!   the tree-view map and that the restored fields are stored.
//!
//! ## Limits
//!
//! - Test-only leaf.

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;
use serde_json::{Value, json};

use super::super::RestoreTreeViewStateWith::Fn as RestoreTreeViewState_With;
use super::super::TreeViewsState::Type as TreeViewsState;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO;

/// Asserts `RestoreTreeViewState_With` completes when its emit callback
/// re-reads the tree-view map and that the restored fields are stored.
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
