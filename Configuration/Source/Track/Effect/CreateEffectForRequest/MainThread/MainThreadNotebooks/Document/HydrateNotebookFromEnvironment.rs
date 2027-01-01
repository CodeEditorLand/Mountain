//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::HydrateNotebookFromEnvironment: environment hydration entry point

/// Environment-based hydration helper for
/// `NotebookProvider::OpenNotebookDocument`: resolves the managed run time,
/// deserializes a `file:` notebook through the matching serializer and pulls
/// its cell status-bar items.
pub async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Key: &str,

	URI: &Value,

	ViewType: &str,
) -> Option<Value> {
	let RunTime = Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())?;

	let Normalized =
		super::HydrateNotebook::Fn(&RunTime, Key, URI, ViewType).await;

	if Normalized.is_some() {
		let StatusViewType = Environment
			.ApplicationState
			.Feature
			.MainThread
			.Notebooks
			.Documents
			.Get(Key)
			.and_then(|Document| {
				Document
					.get("viewType")
					.and_then(Value::as_str)
					.map(str::to_string)
			})
			.unwrap_or_else(|| ViewType.to_string());

		super::ProvideCellStatusBar::Fn(&RunTime, Key, URI, &StatusViewType)
			.await;
	}

	Normalized
}

use std::sync::Arc;

use serde_json::Value;
use tauri::Manager;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
