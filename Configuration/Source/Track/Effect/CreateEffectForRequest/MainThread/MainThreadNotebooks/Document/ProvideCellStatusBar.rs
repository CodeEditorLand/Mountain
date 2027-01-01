//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Document::ProvideCellStatusBar: cell status-bar pull

/// Pulls the cell status-bar items for every cell of `Key` through the
/// matching ext-host providers and emits `sky://notebook/cell-status-bar`.
pub(in super::super) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Key:&str,

	URI:&Value,

	ViewType:&str,
) {

	let State =
		&run_time.Environment.ApplicationState.Feature.MainThread.Notebooks;

	let Some(Cells) = State.Documents.Get(Key).and_then(|Document| {
		Document.get("cells").and_then(Value::as_array).cloned()
	}) else {
		return;
	};

	let Handles:Vec<String> = State
		.CellStatusBarProviders
		.Keys()
		.into_iter()
		.filter(|Handle| {
			State
				.CellStatusBarProviders
				.Get(Handle)
				.map(|Entry| {
					let NotebookType = Entry
						.get("notebookType")
						.and_then(Value::as_str)
						.unwrap_or("");

					NotebookType.is_empty() || NotebookType == ViewType
				})
				.unwrap_or(false)
		})
		.collect();

	if Handles.is_empty() {
		return;
	}

	for Index in 0..Cells.len() {
		for Handle in &Handles {
			let Ok(Answer) = ReverseRequest(
				run_time,

				"ExtHostNotebook$provideNotebookCellStatusBarItems",

				json!([HandleValue(Handle), URI, Index]),

				5000,
			)
			.await
			else {
				continue;
			};

			if Answer.is_null() {
				continue;
			}

			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&run_time.Environment.ApplicationHandle,

				SkyEvent::Enum::NotebookCellStatusBar.AsStr(),

				json!({
					"cacheId": Answer.get("cacheId").cloned().unwrap_or(Value::Null),
					"index": Index,
					"items": Answer.get("items").cloned().unwrap_or_else(|| json!([])),
					"providerHandle": HandleValue(Handle),
					"uri": URI,
				}),
			);

			if let Some(CacheID) = Answer
				.get("cacheId")
				.cloned()
				.filter(|CacheID| !CacheID.is_null())

			{
				#[cfg(feature = "ReactorBestEffort")]
				{
					crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
						"cocoon-main",

						&("ExtHostNotebook$releaseNotebookCellStatusBarItems"
						.to_string()),

						json!([CacheID]),
					);
				}

				#[cfg(not(feature = "ReactorBestEffort"))]
				{
					match Vine::Client::Dispatch::SendNotification::Fn(
						"cocoon-main".to_string(),

						"ExtHostNotebook$releaseNotebookCellStatusBarItems"
							.to_string(),

						json!([CacheID]),
					)
					.await
					{
						Ok(()) => {},

						Err(Error) => {
							crate::dev_log!(
								"ipc",

								"warn: [SkyEmit] Cocoon notification failed: {:?}",

								Error
							);
						},
					}
				}
			}
		}
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::Emitter;

use Common::IPC::SkyEvent;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use super::super::super::super::Utilities::{
	HandleValue::Fn as HandleValue,
	ReverseRequest::Fn as ReverseRequest,
};
