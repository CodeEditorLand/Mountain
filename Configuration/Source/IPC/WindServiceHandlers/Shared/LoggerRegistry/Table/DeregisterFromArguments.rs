//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::DeregisterFromArguments: parse deregister
//!
//! ## Contract
//!
//! - `Fn(Arguments)`: deregisters a logger from `deregisterLogger` arguments.
//!
//! ## Limits
//!
//! - A missing logger name logs a warning and removes nothing.

/// Deregisters a logger from `deregisterLogger` arguments.
pub fn Fn(Arguments:&[Value]) {

	let Some(Name) = Arguments
		.first()
		.and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of)

	else {
		dev_log!(
			"vscode-log",

			"warn: [LoggerRegistry] deregisterLogger without a logger name"
		);

		return;
	};

	Deregister::Fn(&Name);
}

use serde_json::Value;

use super::Deregister;

use crate::dev_log;
