//! # Mountain::IPC::WindServiceHandlers::Model::ModelRouter: route model and textFile commands
//!
//! ## Contract
//!
//! - `route(<ApplicationHandle>, <RunTime>, <Command>, <Arguments>) ->
//!   Option<Result<Value, String>>`: dispatches `textFile:read`, `:write`,
//!   `:save`, `model:open`, `:close`, `:get`, `:getAll`, `:updateContent` and
//!   relays `text:open` / `workspace:openTextDocument` as
//!   `sky://window/showTextDocument` events.
//! - `MUST` forward model/textFile calls to the sibling handlers with the
//!   shared runtime (mechanism: `Compositional::Lookup!` rows).
//! - Refuses any other command with `None` (mechanism: `Lookup!` fallback).
//!
//! ## Limits
//!
//! - The `text:open`/`workspace:openTextDocument` relay only emits a Tauri
//!   event; it does not open a document itself.
//! - `textFile:save` is forwarded without a debug log.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	IPC::WindServiceHandlers::Model::{
		ModelClose::Fn as ModelClose,
		ModelGet::Fn as ModelGet,
		ModelGetAll::Fn as ModelGetAll,
		ModelOpen::Fn as ModelOpen,
		ModelUpdateContent::Fn as ModelUpdateContent,
		TextfileRead::Fn as TextfileRead,
		TextfileSave::Fn as TextfileSave,
		TextfileWrite::Fn as TextfileWrite,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes model and textFile commands.
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			Store::Vocabulary::IPC::Text_File_Read => {
				dev_log!("textfile", "{}", command);

				Some(TextfileRead(RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Text_File_Write => {
				dev_log!("textfile", "{}", command);

				Some(TextfileWrite(RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Text_File_Save => Some(TextfileSave(RunTime.clone(), Arguments).await),

			Store::Vocabulary::IPC::Model_Open => {
				dev_log!("model", "{}", Store::Vocabulary::IPC::Model_Open);

				Some(ModelOpen(RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Model_Close => {
				dev_log!("model", "{}", Store::Vocabulary::IPC::Model_Close);

				Some(ModelClose(RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Model_Get => {
				dev_log!("model", "{}", Store::Vocabulary::IPC::Model_Get);

				Some(ModelGet(RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Model_Get_All => {
				dev_log!("model", "{}", Store::Vocabulary::IPC::Model_Get_All);

				Some(ModelGetAll(RunTime.clone()).await)
			},

			// relay open intent to Sky so Monaco loads the document
			Store::Vocabulary::IPC::Text_Open | Store::Vocabulary::IPC::Workspace_Open_Text_Document => {
				let URIStr = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

				if !URIStr.is_empty() {
					let _ = ApplicationHandle.emit(
						"sky://window/showTextDocument",

						json!({ "uri": URIStr }),
					);
				}

				Some(Store::Discard::Ack(Store::Discard::Reason::New("Model:ModelRouter")))
			},

			Store::Vocabulary::IPC::Model_Update_Content => {
				dev_log!("model", "{}", Store::Vocabulary::IPC::Model_Update_Content);

				Some(ModelUpdateContent(RunTime.clone(), Arguments).await)
			},
		},

		Fallback: None,
	}
}
