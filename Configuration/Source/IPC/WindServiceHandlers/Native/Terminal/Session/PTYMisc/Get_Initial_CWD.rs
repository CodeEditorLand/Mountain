//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_Initial_CWD::Fn: Get_Initial_CWD

/// `localPty:getInitialCwd(id)`: the terminal state's recorded working
/// directory, which `setCwd` can update.
pub fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: &[Value],
) -> Result<Value, String> {
	match RunTime
		.Environment
		.ApplicationState
		.Feature
		.Terminals
		.Get(super::ID_From_Args::Fn(Arguments))
	{
		Some(State) => Ok(json!(State.GetWorkingDirectory())),

		None => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Terminal:PTYMisc",
				),
			)
		},
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
