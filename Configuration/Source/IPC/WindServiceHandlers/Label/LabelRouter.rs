//! # Mountain::IPC::WindServiceHandlers::Label::LabelRouter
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
		"label:getUri" => {
			dev_log!("label", "label:getUri");

			Some(LabelGetURI(RunTime.clone(), Arguments).await)
		},

		"label:getWorkspace" => {
			dev_log!("label", "label:getWorkspace");

			Some(LabelGetWorkSpace(RunTime.clone()).await)
		},

		"label:getBase" => {
			dev_log!("label", "label:getBase");

			Some(LabelGetBase(Arguments).await)
		},

		_ => None,
	}
}
