//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Router: storage command router
//!
//! ## Contract
//!
//! - `route(Arc<ApplicationRunTime>, AppHandle, &str, Vec<Value>) ->
//!   Option<Result<Value, String>>`: dispatches `storage:get`, `:set`,
//!   `:getItems`, `:updateItems`, `:delete` and `:keys` to their handlers;
//!   `:optimize` flushes pending debounced writes for both scopes; `:isUsed`
//!   answers the active-storage path query; `:close` acks `null`;
//!   `:onDidChangeItems` and `:logStorage` ack `null` and emit
//!   `sky://storage/changed`; `storage:getFallbackApplicationStorageItems`
//!   returns `[]`.
//! - Refuses any other command by returning `None` (mechanism: `Fallback:
//!   None`).
//!
//! ## Limits
//!
//! - Does not implement storage reads or writes itself; it delegates to child
//!   handlers.
//! - Ignores the `sky://storage/changed` emit result; `:optimize` logs and
//!   awaits `FlushPendingWrites` without returning a failure.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Routes a storage command and returns `Some` with the handler result, or
/// `None` when the command is not handled.
pub(crate) async fn route(
	RunTime: Arc<ApplicationRunTime>,

	ApplicationHandle: tauri::AppHandle,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			Store::Foundation::Vocabulary::IPC::Storage::Get::Const => Some(StorageGet(RunTime, Arguments).await),

			Store::Foundation::Vocabulary::IPC::Storage::Set::Const => Some(StorageSet(RunTime, Arguments).await),

			Store::Foundation::Vocabulary::IPC::Storage::Get_Items::Const => Some(StorageGetItems(RunTime, Arguments).await),

			Store::Foundation::Vocabulary::IPC::Storage::Update_Items::Const => {
				Some(StorageUpdateItems(RunTime, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Storage::Delete::Const => Some(StorageDelete(RunTime, Arguments).await),

			Store::Foundation::Vocabulary::IPC::Storage::Keys::Const => Some(StorageKeys(RunTime).await),

			Store::Foundation::Vocabulary::IPC::Storage::Optimize::Const => {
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

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Storage:Router")))
			},

			Store::Foundation::Vocabulary::IPC::Storage::Is_Used::Const => {
				dev_log!("storage", "{}", Store::Foundation::Vocabulary::IPC::Storage::Is_Used::Const);

				Some(StorageIsUsed(RunTime, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Storage::Close::Const => {
				dev_log!("storage", "{}", Store::Foundation::Vocabulary::IPC::Storage::Close::Const);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Storage:Router")))
			},

			// Stock VS Code exposes `onDidChangeItems` as a channel
			// event; ack it and mirror the payload on
			// `sky://storage/changed` below.
			Store::Foundation::Vocabulary::IPC::Storage::On_Did_Change_Items::Const | Store::Foundation::Vocabulary::IPC::Storage::Log_Storage::Const => {
				dev_log!("storage-verbose", "{} (event ack)", command);

				// Emit `sky://storage/changed` so Wind's listen() bridge
				// receives storage events for reactive consumers.
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				let _ = crate::IPC::SkyEmit::LogSkyEmit(&ApplicationHandle, "sky://storage/changed", &Payload);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Storage:Router")))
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

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	Environment::Transport::StorageProvider::Debouncer::FlushPendingWrites::Fn as FlushPendingWrites,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
use super::{
	StorageDelete::Fn as StorageDelete,
	StorageGet::Fn as StorageGet,
	StorageGetItems::Fn as StorageGetItems,
	StorageIsUsed::Fn::Fn as StorageIsUsed,
	StorageKeys::Fn as StorageKeys,
	StorageSet::Fn as StorageSet,
	StorageUpdateItems::Fn as StorageUpdateItems,
};
