//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Label: dispatch label wire methods
//!
//! ## Contract
//!
//! - `route(RunTime, command, Arguments) -> Option<Result<Value, String>>`:
//!   dispatches `label:getUri` to `LabelGetURI`, `label:getWorkspace` to
//!   `LabelGetWorkSpace` and `label:getBase` to `LabelGetBase`.
//! - Refuses any other command by returning `None` so the caller's chain
//!   continues (mechanism: `match` with `_` arm).
//!
//! ## Limits
//!
//! - `label:getWorkspace` receives the run time only; the other two also
//!   receive `Arguments`.
//! - Each handled command is logged before dispatch.

/// Routes label commands, returning `Some(result)` for handled commands and
/// `None` otherwise.
///
/// # Errors
///
/// Returns `Some(Err)` when the matched handler returns an error string.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {

	match command {
		Store::Foundation::Vocabulary::IPC::Label_Get_URI => {
			dev_log!(
				"label",

				"{}",

				Store::Foundation::Vocabulary::IPC::Label_Get_URI
			);

			Some(LabelGetURI(RunTime.clone(), Arguments).await)
		},

		Store::Foundation::Vocabulary::IPC::Label_Get_Workspace => {
			dev_log!(
				"label",

				"{}",

				Store::Foundation::Vocabulary::IPC::Label_Get_Workspace
			);

			Some(LabelGetWorkSpace(RunTime.clone()).await)
		},

		Store::Foundation::Vocabulary::IPC::Label_Get_Base => {
			dev_log!(
				"label",

				"{}",

				Store::Foundation::Vocabulary::IPC::Label_Get_Base
			);

			Some(LabelGetBase(Arguments).await)
		},

		_ => None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Workspace::Navigation::Label::{
		LabelGetBase::Fn as LabelGetBase,
		LabelGetURI::Fn as LabelGetURI,
		LabelGetWorkSpace::Fn as LabelGetWorkSpace,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
