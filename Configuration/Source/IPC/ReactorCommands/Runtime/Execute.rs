//! # LibraryMountain::IPC::ReactorCommands::Runtime::Execute: run the existing native handler
//!
//! ## Contract
//!
//! - `Fn(command)` calls the existing `FileReadNative::Fn`,
//!   `FileStatNative::Fn` or `FileReaddirNative::Fn` with a reconstructed
//!   one-element `Value::String(path)` argument so output and error semantics
//!   stay identical to the default dispatcher.
//!
//! ## Limits
//!
//! - No filesystem or error logic lives here; the handlers own it.

/// Executes one typed command through its existing native handler.
///
/// # Errors
///
/// Returns the handler's own error string unchanged.
pub async fn Fn(Decoded:Command::Enum) -> Result<Value, String> {
	match Decoded {
		Command::Enum::ReadFile { path } => {
			FileReadNative::Fn(vec![Value::String(path)]).await
		},

		Command::Enum::Stat { path } => {
			FileStatNative::Fn(vec![Value::String(path)]).await
		},

		Command::Enum::ReadDir { path } => {
			FileReaddirNative::Fn(vec![Value::String(path)]).await
		},
	}
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::{
	FileReadNative,
	FileReaddirNative,
	FileStatNative,
};
use super::super::Command;
