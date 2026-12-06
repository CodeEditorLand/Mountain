//! Spawn a new PTY through `Terminal::Provider::Trait::CreateTerminal`.
//! `Options` carries shell path, args, cwd, env, name. Returns a
//! provider-assigned terminal id (`u64`) which Wind uses for
//! every subsequent send/show/dispose call.

use std::sync::Arc;

use CommonLibrary::Terminal;

use CommonLibrary::Terminal::Provider::Trait as _;
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_val,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Options = arg_val(&Arguments, 0);

	RunTime
		.Environment
		.CreateTerminal(Options)
		.await
		.map_err(|Error| format!("terminal:create failed: {}", Error))
}
