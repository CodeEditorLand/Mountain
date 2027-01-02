//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::ModelRouter: route model and textFile commands
//!
//! ## Contract
//!
//! - `route(<ApplicationHandle>, <RunTime>, <Command>, <Arguments>) ->
//!   Option<Result<Value, String>>`: dispatches `textFile:read`, `:write`,
//!   `:save`, `model:open`, `:close`, `:get`, `:getAll`, `:updateContent`,
//!   `:revert`, `:setEncoding`, `:setReadonly` and relays `text:open` /
//!   `workspace:openTextDocument` as `sky://window/showTextDocument` events.
//! - `MUST` forward model/textFile calls to the sibling handlers with the
//!   shared runtime (mechanism: `Compositional::Lookup!` rows).
//! - Refuses any other command with `None` (mechanism: `Lookup!` fallback).
//!
//! ## Limits
//!
//! - The `text:open`/`workspace:openTextDocument` relay only emits a Tauri
//!   event; it does not open a document itself.
//! - `textFile:save` is forwarded without a debug log.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Routes model and textFile commands.
pub(crate) async fn route(
	ApplicationHandle: tauri::AppHandle,

	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			Store::Foundation::Vocabulary::IPC::Text_File::Read::Const => {
				dev_log!("textfile", "{}", command);

				Some(TextfileRead(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Text_File::Write::Const => {
				dev_log!("textfile", "{}", command);

				Some(TextfileWrite(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Text_File::Save::Const => Some(TextfileSave(RunTime.clone(), Arguments).await),

			Store::Foundation::Vocabulary::IPC::Model::Open::Const => {
				dev_log!("model", "{}", Store::Foundation::Vocabulary::IPC::Model::Open::Const);

				Some(ModelOpen(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Model::Revert::Const => {
				dev_log!("model", "{}", Store::Foundation::Vocabulary::IPC::Model::Revert::Const);

				Some(ModelRevert(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Model::Set_Encoding::Const => {
				dev_log!(
					"model",

					"{}",

					Store::Foundation::Vocabulary::IPC::Model::Set_Encoding::Const
				);

				Some(ModelSetEncoding(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Model::Set_Readonly::Const => {
				dev_log!(
					"model",

					"{}",

					Store::Foundation::Vocabulary::IPC::Model::Set_Readonly::Const
				);

				Some(ModelSetReadonly(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Model::Close::Const => {
				dev_log!("model", "{}", Store::Foundation::Vocabulary::IPC::Model::Close::Const);

				Some(ModelClose(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Model::Get::Const => {
				dev_log!("model", "{}", Store::Foundation::Vocabulary::IPC::Model::Get::Const);

				Some(ModelGet(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Model::Get_All::Const => {
				dev_log!("model", "{}", Store::Foundation::Vocabulary::IPC::Model::Get_All::Const);

				Some(ModelGetAll(RunTime.clone()).await)
			},

			// Relay open intent to Sky so Monaco loads the document. The pure
			// decision (URI extraction, event and payload) is owned by the
			// `VSCodeAPI/workspace/openTextDocument` tile; this arm only
			// performs the emit.
			Store::Foundation::Vocabulary::IPC::Text::Open::Const | Store::Foundation::Vocabulary::IPC::Workspace::Open_Text_Document::Const => {
				let Args_JSON =
					serde_json::to_string(&Arguments).unwrap_or_else(|_| "[]".to_string());

				if let Ok(Text) = crate::Tile::Layer::Dispatch::Fn(
					crate::VSCodeAPI::workspace::openTextDocument::Contract::SURFACE::Const,

					&Args_JSON,
				)

				{
					if let Ok(Value::Object(Fields)) = serde_json::from_str::<Value>(&Text) {
						if let (Some(Event), Some(Payload)) = (
							Fields.get("event").and_then(Value::as_str),

							Fields.get("payload").cloned(),
						) {
							let _ = crate::IPC::SkyEmit::LogSkyEmit(&ApplicationHandle, Event, Payload);
						}
					}
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("OpenTextDocument:Relayed")))
			},

			Store::Foundation::Vocabulary::IPC::Model::Update_Content::Const => {
				dev_log!("model", "{}", Store::Foundation::Vocabulary::IPC::Model::Update_Content::Const);

				Some(ModelUpdateContent(RunTime.clone(), Arguments).await)
			},
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Editor::Model::{
		Document::{
			ModelClose::Fn as ModelClose,
			ModelGet::Fn as ModelGet,
			ModelGetAll::Fn as ModelGetAll,
			ModelOpen::Fn as ModelOpen,
			ModelRevert::Fn as ModelRevert,
			ModelSetEncoding::Fn as ModelSetEncoding,
			ModelSetReadonly::Fn as ModelSetReadonly,
			ModelUpdateContent::Fn::Fn as ModelUpdateContent,
		},
		Textfile::{
			TextfileRead::Fn as TextfileRead,
			TextfileSave::Fn as TextfileSave,
			TextfileWrite::Fn as TextfileWrite,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
