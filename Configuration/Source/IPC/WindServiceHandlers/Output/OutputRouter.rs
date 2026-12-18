//! # Mountain::IPC::WindServiceHandlers::Output::OutputRouter
//!
//! ## What this is
//!
//! Output channel command router: dispatches `output:create`, `:append`,
//! `:appendLine`, `:clear`, `:show`, `:replace` and `:dispose` via
//! `Connective::Lookup!` on the `"output"` log channel.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Output::{
		OutputAppend::Fn as OutputAppend,
		OutputAppendLine::Fn as OutputAppendLine,
		OutputClear::Fn as OutputClear,
		OutputCreate::Fn as OutputCreate,
		OutputDispose::Fn as OutputDispose,
		OutputReplace::Fn as OutputReplace,
		OutputShow::Fn as OutputShow,
	},
	dev_log,
};

/// Routes output channel commands.
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Connective::Lookup! {
		Match: command,

		Rows: {
			Store::Vocabulary::IPC::Output_Create => {
				Some(OutputCreate(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Output_Append => {
				dev_log!("output", "{}", command);

				Some(OutputAppend(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Output_Append_Line => {
				dev_log!("output", "{}", command);

				Some(OutputAppendLine(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Output_Clear => {
				dev_log!("output", "{}", command);

				Some(OutputClear(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Output_Show => {
				dev_log!("output", "{}", command);

				Some(OutputShow(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Output_Replace => {
				dev_log!("output", "{}", command);

				Some(OutputReplace(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Output_Dispose => {
				dev_log!("output", "{}", command);

				Some(OutputDispose(ApplicationHandle.clone(), Arguments).await)
			},
		},

		Fallback: None,
	}
}
