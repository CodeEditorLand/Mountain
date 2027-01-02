//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Output::OutputRouter: output command router
//!
//! ## Contract
//!
//! - `route(AppHandle, &str, Vec<Value>) -> Option<Result<Value, String>>`:
//!   dispatches `output:create`, `:append`, `:appendLine`, `:clear`, `:show`,
//!   `:replace` and `:dispose` via `Compositional::Lookup!`, logging to the
//!   `"output"` channel.
//! - Refuses any other command by returning `None` (mechanism: `Fallback:
//!   None`).
//!
//! ## Limits
//!
//! - Does not implement the handlers itself; it delegates to the child atoms
//!   and returns their `Result`.

/// Routes an output channel command and returns `Some` with the handler
/// result, or `None` when the command is not one of the seven output methods.
pub(crate) async fn route(
	ApplicationHandle: tauri::AppHandle,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			Store::Foundation::Vocabulary::IPC::Output::Create::Const => {
				Some(OutputCreate(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Output::Append::Const => {
				dev_log!("output", "{}", command);

				Some(OutputAppend(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Output::Append_Line::Const => {
				dev_log!("output", "{}", command);

				Some(OutputAppendLine(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Output::Clear::Const => {
				dev_log!("output", "{}", command);

				Some(OutputClear(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Output::Show::Const => {
				dev_log!("output", "{}", command);

				Some(OutputShow(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Output::Replace::Const => {
				dev_log!("output", "{}", command);

				Some(OutputReplace(ApplicationHandle.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Output::Dispose::Const => {
				dev_log!("output", "{}", command);

				Some(OutputDispose(ApplicationHandle.clone(), Arguments).await)
			},
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Editor::Output::{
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
