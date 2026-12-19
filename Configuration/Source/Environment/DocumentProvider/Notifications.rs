//! # Mountain::Environment::DocumentProvider::Notifications: model events
//!
//! ## Contract
//!
//! - `NotifyModelAdded(<Environment>, <DocumentStateDTO>)`: sends
//!   `$acceptModelAdded` to `cocoon-main`.
//! - `NotifyModelChanged(<Environment>, <URI>, <NewVersion>, <Changes>, <IsDirty>, <IsUndoing>, <IsRedoing>)`:
//!   sends `$acceptModelChanged` with `versionId`, `changes`, `isDirty`,
//!   `isUndoing` and `isRedoing`.
//! - `NotifyModelSaved(<Environment>, <URI>)`: sends `$acceptModelSaved`.
//! - `NotifyModelRemoved(<Environment>, <URI>)`: sends `$acceptModelRemoved`.
//! - `MUST` use `{external, $mid: 1}` URI components for changed, saved and
//!   removed.
//!
//! ## Limits
//!
//! - Fire-and-forget: send failures are logged and never propagated.
//!
//! Cohesive mechanism: NotifyModelAdded, NotifyModelChanged, NotifyModelSaved
//! and NotifyModelRemoved share the Cocoon document-model notification shape.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
};
use serde_json::{Value, json};
use url::Url;

use crate::dev_log;

/// Notifies Cocoon that a new document model has been added.
pub(super) async fn NotifyModelAdded(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_state_dto:&serde_json::Value,
) {
	let uri_string =
		M!(document_state_dto |> Key("URI") |> Texted |> Or("unknown"));

	dev_log!(
		"model",
		"[DocumentProvider] Notifying ModelAdded for: {}",
		uri_string
	);

	let payload = json!([document_state_dto]);

	let ipc_provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	match ipc_provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$acceptModelAdded".to_string(),
			payload,
		)
		.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send $acceptModelAdded \
				 for {}: {}",
				uri_string,
				error
			);
		},

		Ok(_) => {},
	}
}

/// Builds the `$acceptModelChanged` event body from the workbench state.
///
/// `IsDirty` is the workbench's answer to "is the model dirty after this
/// change", so an undo back to the saved state arrives as `false`.
fn ModelChangedEventData(
	NewVersion:i64,

	Changes:Value,

	IsDirty:bool,

	IsUndoing:bool,

	IsRedoing:bool,
) -> Value {
	json!({
		"changes": Changes,
		"isDirty": IsDirty,
		"isRedoing": IsRedoing,
		"isUndoing": IsUndoing,
		"versionId": NewVersion,
	})
}

/// Notifies Cocoon that a document's content has changed.
pub(super) async fn NotifyModelChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	new_version:i64,

	changes:serde_json::Value,

	is_dirty:bool,

	is_undoing:bool,

	is_redoing:bool,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelChanged for: {}", uri);

	let uri_components = json!({ "$mid": 1, "external": uri.to_string() });

	let event_data = ModelChangedEventData(
		new_version,
		changes,
		is_dirty,
		is_undoing,
		is_redoing,
	);

	let payload = json!([uri_components, event_data]);

	let ipc_provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	match ipc_provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$acceptModelChanged".to_string(),
			payload,
		)
		.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send $acceptModelChanged \
				 for {}: {}",
				uri,
				error
			);
		},

		Ok(_) => {},
	}
}

/// Notifies Cocoon that a document has been saved to disk.
pub(super) async fn NotifyModelSaved(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelSaved for: {}", uri);

	let uri_components = json!({ "$mid": 1, "external": uri.to_string() });

	let payload = json!([uri_components]);

	let ipc_provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	match ipc_provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$acceptModelSaved".to_string(),
			payload,
		)
		.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send $acceptModelSaved \
				 for {}: {}",
				uri,
				error
			);
		},

		Ok(_) => {},
	}
}

/// Notifies Cocoon that a document has been closed or renamed.
pub(super) async fn NotifyModelRemoved(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelRemoved for: {}", uri);

	let uri_components = json!({ "$mid": 1, "external": uri.to_string() });

	let payload = json!([uri_components]);

	let ipc_provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	match ipc_provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$acceptModelRemoved".to_string(),
			payload,
		)
		.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send $acceptModelRemoved \
				 for {}: {}",
				uri,
				error
			);
		},

		Ok(_) => {},
	}
}

/// Proves the model-changed payload carries the workbench's dirty/undo/redo
/// state.
#[cfg(test)]
mod Test {
	use super::*;

	/// The event body must carry the workbench's dirty/undo/redo state, not a
	/// literal `isDirty: true`: a clean edit and an undo back to the saved
	/// state both report clean.
	#[test]
	fn model_changed_event_carries_dirty_undo_redo() {
		let Dirty = ModelChangedEventData(2, json!([]), true, false, false);

		assert_eq!(Dirty["isDirty"], json!(true));

		assert_eq!(Dirty["isUndoing"], json!(false));

		assert_eq!(Dirty["isRedoing"], json!(false));

		let UndoToSaved =
			ModelChangedEventData(3, json!([]), false, true, false);

		assert_eq!(UndoToSaved["isDirty"], json!(false));

		assert_eq!(UndoToSaved["isUndoing"], json!(true));

		let Redo = ModelChangedEventData(4, json!([]), true, false, true);

		assert_eq!(Redo["isRedoing"], json!(true));
	}
}
