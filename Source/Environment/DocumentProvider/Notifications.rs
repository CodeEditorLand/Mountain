//! Document lifecycle notification helpers.
//!
//! Sends LSP-style RPC notifications to the Cocoon extension-host sidecar
//! so its `ExtHostDocuments` model stays in sync with Mountain's
//! `OpenDocuments` state. All four helpers follow the same pattern:
//! serialize a payload, call `IPCProvider::SendNotificationToSideCar`, and
//! log any emit error without propagating it (notifications are
//! fire-and-forget).
//!
//! | Helper | Cocoon RPC method | Trigger |
//! |---|---|---|
//! | `notify_model_added` | `$acceptModelAdded` | document opened / created |
//! | `notify_model_changed` | `$acceptModelChanged` | incremental text edit applied |
//! | `notify_model_saved` | `$acceptModelSaved` | document written to disk |
//! | `notify_model_removed` | `$acceptModelRemoved` | document closed or renamed |

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
};
use serde_json::{Value, json};
use url::Url;

use crate::dev_log;

/// Notifies Cocoon that a new document model has been added.
pub(super) async fn notify_model_added(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_state_dto:&serde_json::Value,
) {
	let uri_string = document_state_dto
		.get("URI")
		.and_then(serde_json::Value::as_str)
		.unwrap_or("unknown");

	dev_log!(
		"model",
		"[DocumentProvider] Notifying ModelAdded for: {}",
		uri_string
	);

	let payload = json!([document_state_dto]);

	let ipc_provider:Arc<dyn IPC::Provider::Trait> = environment.Require();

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
		"versionId": NewVersion,
		"changes": Changes,
		"isDirty": IsDirty,
		"isUndoing": IsUndoing,
		"isRedoing": IsRedoing,
	})
}

/// Notifies Cocoon that a document's content has changed.
pub(super) async fn notify_model_changed(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	new_version:i64,

	changes:serde_json::Value,

	is_dirty:bool,

	is_undoing:bool,

	is_redoing:bool,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelChanged for: {}", uri);

	let uri_components = json!({ "external": uri.to_string(), "$mid": 1 });

	let event_data = ModelChangedEventData(
		new_version,
		changes,
		is_dirty,
		is_undoing,
		is_redoing,
	);

	let payload = json!([uri_components, event_data]);

	let ipc_provider:Arc<dyn IPC::Provider::Trait> = environment.Require();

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
pub(super) async fn notify_model_saved(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelSaved for: {}", uri);

	let uri_components = json!({ "external": uri.to_string(), "$mid": 1 });

	let payload = json!([uri_components]);

	let ipc_provider:Arc<dyn IPC::Provider::Trait> = environment.Require();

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
pub(super) async fn notify_model_removed(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelRemoved for: {}", uri);

	let uri_components = json!({ "external": uri.to_string(), "$mid": 1 });

	let payload = json!([uri_components]);

	let ipc_provider:Arc<dyn IPC::Provider::Trait> = environment.Require();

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
