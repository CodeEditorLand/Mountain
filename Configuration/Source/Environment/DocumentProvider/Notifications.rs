//! # LibraryMountain::Environment::DocumentProvider::Notifications: model events
//!
//! ## Contract
//!
//! - `NotifyModelAdded(<Environment>, <DocumentStateDTO>)`: sends
//!   `$acceptModelAdded` to `cocoon-main`.
//! - `NotifyModelChanged(<Environment>, <URI>, <NewVersion>, <Changes>,
//!   <IsDirty>, <IsUndoing>, <IsRedoing>)`: sends `$acceptModelChanged` with
//!   `versionId`, `changes`, `isDirty`, `isUndoing` and `isRedoing`.
//! - `NotifyModelSaved(<Environment>, <URI>)`: sends `$acceptModelSaved`.
//! - `NotifyModelRemoved(<Environment>, <URI>)`: sends `$acceptModelRemoved`.
//! - `NotifyModelLanguageChanged(<Environment>, <URI>, <LanguageId>)`: sends
//!   `$acceptModelLanguageChanged` with `[uriComponents, languageId]`.
//! - `NotifyDirtyStateChanged(<Environment>, <URI>, <IsDirty>)`: sends
//!   `$acceptDirtyStateChanged` with `[uriComponents, isDirty]`.
//! - `NotifyReadonlyStateChanged(<Environment>, <URI>, <IsReadonly>)`: sends
//!   `$acceptReadonlyStateChanged` with `[uriComponents, isReadonly]`.
//! - `NotifyEncodingChanged(<Environment>, <URI>, <Encoding>)`: sends
//!   `$acceptEncodingChanged` with `[uriComponents, encoding]`.
//! - `NotifyModelContentReplaced(<Environment>, <URI>, <Version>, <Content>,
//!   <IsDirty>)`: sends a full-content `$acceptModelChanged` event with `{
//!   changes: [], content, isDirty, versionId }`.
//! - `MUST` use `{external, $mid: 1}` URI components for changed, saved,
//!   removed and metadata notifications.
//!
//! ## Limits
//!
//! - Fire-and-forget: send failures are logged and never propagated.
//!
//! Cohesive mechanism: NotifyModelAdded, NotifyModelChanged, NotifyModelSaved,
//! NotifyModelRemoved and the metadata senders share the Cocoon document-model
//! notification shape.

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
pub(crate) async fn NotifyModelAdded(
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

	match {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Eliminated
	}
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
pub(crate) async fn NotifyModelChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	new_version:i64,

	changes:serde_json::Value,

	is_dirty:bool,

	is_undoing:bool,

	is_redoing:bool,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelChanged for: {}", uri);

	let payload = json!([
		json!({ "$mid": 1, "external": uri.to_string() }),
		ModelChangedEventData(
			new_version,
			changes,
			is_dirty,
			is_undoing,
			is_redoing,
		)
	]);

	match {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Eliminated
	}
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
pub(crate) async fn NotifyModelSaved(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelSaved for: {}", uri);

	let payload = json!([json!({ "$mid": 1, "external": uri.to_string() })]);

	match {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Eliminated
	}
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
pub(crate) async fn NotifyModelRemoved(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,
) {
	dev_log!("model", "[DocumentProvider] Notifying ModelRemoved for: {}", uri);

	let payload = json!([json!({ "$mid": 1, "external": uri.to_string() })]);

	match {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Eliminated
	}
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

/// Sends one document-metadata notification with the tagged URI components.
async fn SendDocumentMetadata(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	method:&str,

	uri:&Url,

	value:Value,
) {
	dev_log!("model", "[DocumentProvider] Notifying {} for: {}", method, uri);

	let payload =
		json!([json!({ "$mid": 1, "external": uri.to_string() }), value]);

	match {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		method.to_string(),
		payload,
	)
	.await
	{
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to send {} for {}: {}",
				method,
				uri,
				error
			);
		},

		Ok(_) => {},
	}
}

/// Notifies Cocoon that a document's language identifier changed.
pub(crate) async fn NotifyModelLanguageChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	language_id:&str,
) {
	SendDocumentMetadata(
		Environment,
		"$acceptModelLanguageChanged",
		uri,
		json!(language_id),
	)
	.await;
}

/// Notifies Cocoon that a document's dirty flag changed.
pub(crate) async fn NotifyDirtyStateChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	is_dirty:bool,
) {
	SendDocumentMetadata(
		Environment,
		"$acceptDirtyStateChanged",
		uri,
		json!(is_dirty),
	)
	.await;
}

/// Notifies Cocoon that a document's read-only flag changed.
pub(crate) async fn NotifyReadonlyStateChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	is_readonly:bool,
) {
	SendDocumentMetadata(
		Environment,
		"$acceptReadonlyStateChanged",
		uri,
		json!(is_readonly),
	)
	.await;
}

/// Notifies Cocoon that a document's encoding changed.
pub(crate) async fn NotifyEncodingChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	encoding:&str,
) {
	SendDocumentMetadata(
		Environment,
		"$acceptEncodingChanged",
		uri,
		json!(encoding),
	)
	.await;
}

/// Notifies Cocoon that a document's full content was replaced (revert).
pub(crate) async fn NotifyModelContentReplaced(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:&Url,

	new_version:i64,

	content:&str,

	is_dirty:bool,
) {
	dev_log!(
		"model",
		"[DocumentProvider] Notifying ModelContentReplaced for: {}",
		uri
	);

	let payload = json!([
		json!({ "$mid": 1, "external": uri.to_string() }),
		json!({
			"changes": [],
			"content": content,
			"isDirty": is_dirty,
			"versionId": new_version,
		})
	]);

	match {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Eliminated
	}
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
				"error: [DocumentProvider] Failed to send \
				 $acceptModelChanged for {}: {}",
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

		assert_eq!(
			ModelChangedEventData(4, json!([]), true, false, true)["isRedoing"],
			json!(true)
		);
	}
}
