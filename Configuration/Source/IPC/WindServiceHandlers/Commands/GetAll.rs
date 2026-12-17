//! # Mountain::IPC::WindServiceHandlers::Commands::GetAll
//!
//! ## What this is
//!
//! Wire method `commands:getAll`: returns all registered command IDs from
//! Mountain's `CommandRegistry`.
//!
//! ## What it refuses
//!
//! - Registry errors: returned as `"commands:getAll failed: …"`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	use CommonLibrary::Command::{Executor, Executor::Trait as _};

	let Commands = RunTime
		.Environment
		.GetAllCommands()
		.await
		.map_err(|Error| format!("commands:getAll failed: {}", Error))?;

	Ok(json!(Commands))
}
