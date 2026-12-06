//! Wire method: `commands:getAll`.
//! Returns all registered command IDs from Mountain's CommandRegistry.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	use CommonLibrary::Command::Executor;
	use CommonLibrary::Command::Executor::Trait as _;

	let Commands = RunTime
		.Environment
		.GetAllCommands()
		.await
		.map_err(|Error| format!("commands:getAll failed: {}", Error))?;

	Ok(json!(Commands))
}
