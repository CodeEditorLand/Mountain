//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageIsUsed::Fn::Fn: storage:isUsed handler

/// Answers whether the requested path is inside an active storage directory.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let Requested = Arguments
		.first()
		.and_then(|Argument| Argument.get("payload"))
		.and_then(Value::as_str)
		.or_else(|| Arguments.first().and_then(Value::as_str))
		.unwrap_or("");

	if Requested.is_empty() {
		return Ok(json!(false));
	}

	Ok(json!(
		[
			({
				RunTime
					.Environment
					.ApplicationState
					.GlobalMementoPath
					.lock()
					.parent()
					.map(|Parent| Parent.to_path_buf())
			}),

			({
				RunTime
					.Environment
					.ApplicationState
					.WorkSpaceMementoPath
					.lock()
					.as_ref()
					.and_then(|Stored| {
						Stored.parent().map(|Parent| Parent.to_path_buf())
					})
			})
		]
		.into_iter()
		.flatten()
		.any(|Directory| {
			Contains(&Normalize(Path::new(Requested)), &Normalize(&Directory))
		})
	))
}

use std::{path::Path, sync::Arc};

use serde_json::{Value, json};

use super::{Contains::Fn as Contains, Normalize::Fn as Normalize};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
