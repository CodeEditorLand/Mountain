//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::ModelChangedEventData: fn

use std::sync::Arc;
use Common::{
	Environment::Requires::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
};
use serde_json::{Value, json};
use url::Url;
use crate::dev_log;

/// Builds the `$acceptModelChanged` event body from the workbench state.
///
/// `IsDirty` is the workbench's answer to "is the model dirty after this
/// change", so an undo back to the saved state arrives as `false`.
pub(in super::super) fn Fn(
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
