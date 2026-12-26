//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_Cwd::Fn: Get_Cwd

/// `localPty:getCwd(id)`: the terminal process's current directory.
pub fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:&[Value],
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
				Some(PID) => Ok(json!(super::Cwd_Of::Fn(PID, &Fallback))),

				None => Ok(json!(Fallback)),
			}
		},

		None => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"Terminal:PTYMisc",
				),
			)
		},
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
