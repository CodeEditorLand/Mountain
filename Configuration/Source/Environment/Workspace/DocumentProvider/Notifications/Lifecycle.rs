//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::Lifecycle: model lifecycle events
//!
//! Router for model lifecycle notifications and the model-changed event body;
//! each child owns one leaf.

/// NotifyModelAdded.
#[path = "NotifyModelAdded.rs"]
pub mod NotifyModelAdded;

/// ModelChangedEventData.
#[path = "ModelChangedEventData.rs"]
pub mod ModelChangedEventData;

/// NotifyModelChanged.
#[path = "NotifyModelChanged.rs"]
pub mod NotifyModelChanged;

/// NotifyModelSaved.
#[path = "NotifyModelSaved.rs"]
pub mod NotifyModelSaved;

/// NotifyModelRemoved.
#[path = "NotifyModelRemoved.rs"]
pub mod NotifyModelRemoved;

/// NotifyModelContentReplaced.
#[path = "NotifyModelContentReplaced.rs"]
pub mod NotifyModelContentReplaced;

/// Proves the model-changed payload carries the workbench's dirty/undo/redo
/// state.
#[cfg(test)]
mod Test {
	/// The event body must carry the workbench's dirty/undo/redo state, not a
	/// literal `isDirty: true`: a clean edit and an undo back to the saved
	/// state both report clean.
	#[test]
	fn model_changed_event_carries_dirty_undo_redo() {
		let Dirty = ModelChangedEventData::Fn(2, json!([]), true, false, false);

		assert_eq!(Dirty["isDirty"], json!(true));

		assert_eq!(Dirty["isUndoing"], json!(false));

		assert_eq!(Dirty["isRedoing"], json!(false));

		let UndoToSaved =
			ModelChangedEventData::Fn(3, json!([]), false, true, false);

		assert_eq!(UndoToSaved["isDirty"], json!(false));

		assert_eq!(UndoToSaved["isUndoing"], json!(true));

		assert_eq!(
			ModelChangedEventData::Fn(4, json!([]), true, false, true)["isRedoing"],

			json!(true)
		);
	}

	use serde_json::json;

	use super::*;
}
