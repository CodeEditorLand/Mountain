//! # Mountain::IPC::WindServiceHandlers::Label
//!
//! ## What this is
//!
//! Label command router: dispatches `label:getUri` → `LabelGetURI`,
//! `label:getWorkspace` → `LabelGetWorkSpace` and `label:getBase` →
//! `LabelGetBase`.
//!
//! ## What it refuses
//!
//! - Any other command: returns `None` so the caller's chain continues.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Navigation::{
		LabelGetBase::Fn as LabelGetBase,
		LabelGetURI::Fn as LabelGetURI,
		LabelGetWorkSpace::Fn as LabelGetWorkSpace,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes label commands. Returns Some(result) for handled commands,
/// None otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		Store::Vocabulary::IPC::Label_Get_Uri => {
			dev_log!("label", "{}", Store::Vocabulary::IPC::Label_Get_Uri);

			Some(LabelGetURI(RunTime.clone(), Arguments).await)
		},

		Store::Vocabulary::IPC::Label_Get_Workspace => {
			dev_log!(
				"label",
				"{}",
				Store::Vocabulary::IPC::Label_Get_Workspace
			);

			Some(LabelGetWorkSpace(RunTime.clone()).await)
		},

		Store::Vocabulary::IPC::Label_Get_Base => {
			dev_log!("label", "{}", Store::Vocabulary::IPC::Label_Get_Base);

			Some(LabelGetBase(Arguments).await)
		},

		_ => None,
	}
}
