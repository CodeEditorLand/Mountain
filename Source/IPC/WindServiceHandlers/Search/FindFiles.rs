//! Wire method: `search:findFiles` / `search:fileSearch`.
//! Delegates to `Workspace::Provider::Trait::FindFilesInWorkspace`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
		arg_bool,
		arg_bool_true,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::Workspace;
	use CommonLibrary::Workspace::Provider::Trait as _;

	let IncludePattern = Arguments.first().cloned().ok_or_else(|| {
		"search:findFiles requires include pattern in slot 0".to_string()
	})?;

	let ExcludePattern = Arguments.get(1).cloned().filter(|V| !V.is_null());

	let MaxResults =
		Arguments.get(2).and_then(|V| V.as_u64()).map(|N| N as usize);

	let UseIgnoreFiles = arg_bool_true(&Arguments, 3);

	let FollowSymlinks = arg_bool(&Arguments, 4);

	dev_log!(
		"search",
		"search:fileSearch delegating to \
		 WorkspaceProvider::FindFilesInWorkspace (ignore={}, symlinks={})",
		UseIgnoreFiles,
		FollowSymlinks
	);

	let URLs = RunTime
		.Environment
		.FindFilesInWorkspace(
			IncludePattern,
			ExcludePattern,
			MaxResults,
			UseIgnoreFiles,
			FollowSymlinks,
		)
		.await
		.map_err(|Error| Error.to_string())?;

	Ok(json!(URLs.into_iter().map(|U| U.to_string()).collect::<Vec<_>>()))
}
