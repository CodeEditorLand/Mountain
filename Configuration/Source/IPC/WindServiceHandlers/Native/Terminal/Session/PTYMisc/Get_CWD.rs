//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_CWD::Fn: Get_CWD

/// `localPty:getCwd(id)`: the terminal process's current directory.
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
		Some(State) => {
			let Fallback = State.GetWorkingDirectory();

			match State.OSProcessIdentifier {
				Some(PID) => Ok(json!(super::CWD_Of::Fn(PID, &Fallback))),

				None => Ok(json!(Fallback)),
			}
		},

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
