//! # Mountain::IPC::WindServiceHandlers::Storage::Router
//!
//! ## What this is
//!
//! Storage command router: `storage:get`, `:set`, `:getItems`, `:updateItems`,
//! `:delete`, `:keys` delegate to handlers; `:optimize` flushes pending
//! debounced writes for both scopes; `:isUsed`/`:close` ack null;
//! `:onDidChangeItems`/ `:logStorage` stub-ack and emit
//! `sky://storage/changed`.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	Environment::StorageProvider::FlushPendingWrites,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};
use super::{
	StorageDelete::Fn as StorageDelete,
	StorageGet::Fn as StorageGet,
	StorageGetItems::Fn as StorageGetItems,
	StorageKeys::Fn as StorageKeys,
	StorageSet::Fn as StorageSet,
	StorageUpdateItems::Fn as StorageUpdateItems,
};

/// Routes storage commands.  Returns `Some(result)` for handled
/// commands, `None` otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	ApplicationHandle:tauri::AppHandle,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Connective::Lookup! {
		Match: command,

		Rows: {
			Store::Vocabulary::IPC::Storage_Get => Some(StorageGet(RunTime, Arguments).await),

			Store::Vocabulary::IPC::Storage_Set => Some(StorageSet(RunTime, Arguments).await),

			Store::Vocabulary::IPC::Storage_Get_Items => Some(StorageGetItems(RunTime, Arguments).await),

			Store::Vocabulary::IPC::Storage_Update_Items => {
				Some(StorageUpdateItems(RunTime, Arguments).await)
			},

			Store::Vocabulary::IPC::Storage_Delete => Some(StorageDelete(RunTime, Arguments).await),

			Store::Vocabulary::IPC::Storage_Keys => Some(StorageKeys(RunTime).await),

			Store::Vocabulary::IPC::Storage_Optimize => {
				// Flush pending debounced writes for both scopes immediately.
				// VS Code calls this before workspace close and hot-reload to
				// ensure state is fully persisted without waiting for the 100 ms
				// debounce window.
				dev_log!("storage", "storage:optimize → flush");

				let GlobalPath = Some(
					(*RunTime
						.Environment
						.ApplicationState
						.GlobalMementoPath
						.lock())
					.clone(),
				);

				let WorkSpacePath = (*RunTime
					.Environment
					.ApplicationState
					.WorkSpaceMementoPath
					.lock())
				.clone();

				let GlobalData = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetGlobalMemento();

				let WorkSpaceData = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetWorkSpaceMemento();

				FlushPendingWrites(
					GlobalPath,

					WorkSpacePath,

					GlobalData,

					WorkSpaceData,
				)
				.await;

				Some(Ok(Value::Null))
			},

			Store::Vocabulary::IPC::Storage_Is_Used => {
				dev_log!("storage", "{}", Store::Vocabulary::IPC::Storage_Is_Used);

				Some(Ok(Value::Null))
			},

			Store::Vocabulary::IPC::Storage_Close => {
				dev_log!("storage", "{}", Store::Vocabulary::IPC::Storage_Close);

				Some(Ok(Value::Null))
			},

			// Stock VS Code exposes `onDidChangeItems` as a channel
			// event. Ack the listen-request; real change delivery is
			// via Tauri event elsewhere.
			Store::Vocabulary::IPC::Storage_On_Did_Change_Items | Store::Vocabulary::IPC::Storage_Log_Storage => {
				dev_log!("storage-verbose", "{} (stub-ack)", command);

				// Emit `sky://storage/changed` so Wind's listen() bridge
				// receives storage events for reactive consumers.
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				let _ = ApplicationHandle.emit("sky://storage/changed", &Payload);

				Some(Ok(Value::Null))
			},

			// Newer workbench: fallback application-scope items when the
			// application storage is unavailable. Land always has its own
			// storage, so there are none.
			"storage:getFallbackApplicationStorageItems" => {
				dev_log!("storage-verbose", "storage:getFallbackApplicationStorageItems");

				Some(Ok(json!([])))
			},
		},

		Fallback: None,
	}
}
