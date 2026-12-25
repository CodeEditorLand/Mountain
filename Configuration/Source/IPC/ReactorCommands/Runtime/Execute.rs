//! # LibraryMountain::IPC::ReactorCommands::Runtime::Execute: run the existing native handler
//!
//! ## Contract
//!
//! - `Fn(command)` calls the existing `FileReadNative::Fn`,
//!   `FileStatNative::Fn`, `FileReaddirNative::Fn`, `FileExistsNative::Fn`,
//!   `FileRealpath::Fn` or `FileWriteNative::Fn` with a reconstructed argument
//!   list so output and error semantics stay identical to the default
//!   dispatcher.
//! - Path-only commands pass one `Value::String(path)` argument.
//! - `WriteFile` passes the resource argument first: a `{ external, fsPath }`
//!   object when the request carried an `external` URI hint, otherwise `{
//!   fsPath }` (or `Value::String(path)` for an empty decoded path) so
//!   `PathExtraction` returns the already decoded path verbatim instead of
//!   normalising it a second time; the content argument is a byte-number array
//!   holding the already decoded bytes, which `FileWriteNative`'s `BufferBytes`
//!   call turns back into the same `Vec<u8>`.
//!
//! ## Limits
//!
//! - No filesystem or error logic lives here; the handlers own it.
//! - Only handlers that need no `ApplicationRunTime` are executed here;
//!   `file:delete`, `file:rename`, `file:mkdir`, `file:copy`, `file:cloneFile`,
//!   `file:readBinary` and `file:writeBinary` stay on the default dispatcher.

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

		Command::Enum::Exists { path } => {
			FileExistsNative::Fn(vec![Value::String(path)]).await
		},

		Command::Enum::Realpath { path } => {
			FileRealpath::Fn(vec![Value::String(path)]).await
		},

		Command::Enum::WriteFile { path, content, external } => {
			let Resource = match (path.is_empty(), external) {
				(true, None) => Value::String(path),

				(_, Some(External)) => {
					json!({ "external": External, "fsPath": path })
				},

				(false, None) => json!({ "fsPath": path }),
			};

			let Content =
				Value::Array(content.into_iter().map(Value::from).collect());

			FileWriteNative::Fn(vec![Resource, Content]).await
		},
	}
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::{
	FileExistsNative,
	FileReadNative,
	FileReaddirNative,
	FileRealpath,
	FileStatNative,
	FileWriteNative,
};
use super::super::Command;
