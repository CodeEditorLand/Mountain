//! # LibraryMountain::IPC::ReactorCommands::Runtime::Execute: run the existing native handler
//!
//! ## Contract
//!
//! - `Fn(command, context)` calls the existing `FileReadNative::Fn`,
//!   `FileStatNative::Fn`, `FileReaddirNative::Fn`, `FileExistsNative::Fn`,
//!   `FileRealpath::Fn` or `FileWriteNative::Fn` with a reconstructed argument
//!   list so output and error semantics stay identical to the default
//!   dispatcher.
//! - With a runtime in `context`, `Delete`, `Rename`, `Move`, `Mkdir`, `Copy`
//!   and `CloneFile` call the existing `FileDeleteNative::Fn`,
//!   `FileRenameNative::Fn`, `FileMkdirNative::Fn` and `FileCloneNative::Fn`
//!   handlers, preserving their Cocoon notifications and will-file-operation
//!   participants. Without a runtime they call the matching `Runtime::Detached`
//!   operation with the same result and error strings.
//! - Path-only commands pass one `Value::String(path)` argument.
//! - `WriteFile` passes the resource argument first: a `{ external, fsPath }`
//!   object when the request carried an `external` URI hint, otherwise `{
//!   fsPath }` (or `Value::String(path)` for an empty decoded path) so
//!   `PathExtraction` returns the already decoded path verbatim instead of
//!   normalising it a second time; the content argument is a byte-number array
//!   holding the already decoded bytes, which `FileWriteNative`'s `BufferBytes`
//!   call turns back into the same `Vec<u8>`.
//! - The mutating handlers receive each decoded path as `{ fsPath: path }` (or
//!   `Value::String(path)` when empty) for the same verbatim-path reason; the
//!   delete handler's optional second argument is `{ recursive }`.
//!
//! ## Limits
//!
//! - No filesystem or error logic lives here for the read-only and writeFile
//!   commands; the handlers own it. Detached mutating execution lives in
//!   `Runtime::Detached`.
//! - The managed binary handlers (`file:readBinary`, `file:writeBinary`) are
//!   not descriptor-backed in this slice.

/// Executes one typed command through its existing native handler.
///
/// # Errors
///
/// Returns the handler's own error string unchanged.
pub async fn Fn(
	Decoded:Command::Enum,

	Context:ExecutionContext::Struct,
) -> Result<Value, String> {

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

		Command::Enum::Delete { path, recursive } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileDeleteNative::Fn(
						RunTime,

						vec![Resource(&path), json!({ "recursive":recursive })],
					)
					.await
				},

				None => Detached::Delete(path, recursive).await,
			}
		},

		Command::Enum::Rename { source, target } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileRenameNative::Fn(
						RunTime,

						vec![Resource(&source), Resource(&target)],
					)
					.await
				},

				None => Detached::Rename(source, target).await,
			}
		},

		Command::Enum::Move { source, target } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileRenameNative::Fn(
						RunTime,

						vec![Resource(&source), Resource(&target)],
					)
					.await
				},

				None => Detached::Rename(source, target).await,
			}
		},

		Command::Enum::Mkdir { path } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileMkdirNative::Fn(RunTime, vec![Resource(&path)]).await
				},

				None => Detached::Mkdir(path).await,
			}
		},

		Command::Enum::Copy { source, target } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileCloneNative::Fn(
						RunTime,

						vec![Resource(&source), Resource(&target)],
					)
					.await
				},

				None => Detached::Clone(source, target).await,
			}
		},

		Command::Enum::CloneFile { source, target } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileCloneNative::Fn(
						RunTime,

						vec![Resource(&source), Resource(&target)],
					)
					.await
				},

				None => Detached::Clone(source, target).await,
			}
		},
	}
}

/// Reconstructs a decoded path argument so the native handler's
/// `PathExtraction` returns it verbatim instead of normalising it again.
fn Resource(Path:&str) -> Value {

	if Path.is_empty() {
		Value::String(String::new())
	} else {
		json!({ "fsPath":Path })
	}
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::{
	FileCloneNative,
	FileDeleteNative,
	FileExistsNative,
	FileMkdirNative,
	FileReadNative,
	FileReaddirNative,
	FileRealpath,
	FileRenameNative,
	FileStatNative,
	FileWriteNative,
};

use super::{
	super::{Command, ExecutionContext},
	Detached,
};
