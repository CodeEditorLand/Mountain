//! # LibraryMountain::Environment::Workspace::DocumentProvider::Notifications::ModelChangedEventData: builds the `$acceptModelChanged` event body from the workbench state

/// Builds the `$acceptModelChanged` event body from the workbench state.
///
/// `IsDirty` is the workbench's answer to "is the model dirty after this
/// change", so an undo back to the saved state arrives as `false`.
pub(crate) fn Fn(
	NewVersion: i64,

	Changes: Value,

	IsDirty: bool,

	IsUndoing: bool,

	IsRedoing: bool,
) -> Value {
	json!({
		"changes": Changes,
		"isDirty": IsDirty,
		"isRedoing": IsRedoing,
		"isUndoing": IsUndoing,
		"versionId": NewVersion,
	})
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	IPC,
	IPC::Provider::IPCProviderTrait as _,
};
use serde_json::{Value, json};
use url::Url;

use crate::dev_log;
