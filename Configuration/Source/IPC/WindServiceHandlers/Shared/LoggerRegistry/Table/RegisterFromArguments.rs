//! # LibraryMountain::IPC::WindServiceHandlers::Shared::LoggerRegistry::Table::RegisterFromArguments: parse register
//!
//! ## Contract
//!
//! - `Fn(Arguments)`: registers a logger from `registerLogger`/`createLogger`
//!   arguments.
//!
//! ## Limits
//!
//! - A missing logger name logs a warning and registers nothing; the resource
//!   defaults to `{ "name": Name }`.

/// Registers a logger from `registerLogger`/`createLogger` arguments.
pub fn Fn(Arguments:&[Value]) {

	let Some(Name) = Arguments
		.first()
		.and_then(crate::IPC::WindServiceHandlers::Dispatch::Arguments::ID_Of)

	else {
		dev_log!(
			"vscode-log",

			"warn: [LoggerRegistry] register/createLogger without a logger name"
		);

		return;
	};

	let Resource = Arguments
		.get(1)
		.cloned()
		.or_else(|| {
			Arguments.first().filter(|First| First.is_object()).cloned()
		})
		.unwrap_or_else(|| serde_json::json!({ "name": Name }));

	Register::Fn(Name, Resource);
}

use serde_json::Value;

use super::Register;

use crate::dev_log;
