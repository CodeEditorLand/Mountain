//! # LibraryMountain::IPC::CommandRuntime::Runtime::Detached: context-free file filesystem execution
//!
//! ## Contract
//!
//! - Each function performs the same `tokio::fs` operation as the matching
//!   native handler and maps failures to the same error strings:
//!   - `Delete` -> `"Failed to delete: <path> (<error>)"`;
//!   - `Rename` -> `"Failed to rename: <source> -> <target> (<error>)"`;
//!   - `Mkdir` -> `"Failed to mkdir: <path> (<error>)"`;
//!   - `Clone` -> `"Failed to create target dir <parent>: <error>"` or `"Failed
//!     to clone: <source> -> <target> (<error>)"`.
//! - Success returns the same typed null acknowledgement as the native handler
//!   (`Ok(Value::Null)`).
//!
//! ## Limits
//!
//! - Detached execution skips the runtime-only side effects the native handlers
//!   perform around the filesystem operation: the `$onWillRunFileOperation`
//!   participant request and the spawned `$acceptDid*Files` Cocoon
//!   notification. With a real `ExecutionContext` runtime,
//!   `Runtime::Execute::Fn` calls the native handler instead and those side
//!   effects run unchanged.

/// Deletes a file, empty directory, or directory tree when `Recursive`.
pub async fn Delete(Path: String, Recursive: bool) -> Result<Value, String> {
	if std::path::Path::new(&Path).is_dir() {
		if Recursive {
			tokio::fs::remove_dir_all(&Path).await
		} else {
			tokio::fs::remove_dir(&Path).await
		}
	} else {
		tokio::fs::remove_file(&Path).await
	}
	.map_err(|E| format!("Failed to delete: {} ({})", Path, E))?;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileDeleteNative",
		),
	)
}

/// Renames `Source` to `Target`.
pub async fn Rename(Source: String, Target: String) -> Result<Value, String> {
	tokio::fs::rename(&Source, &Target).await.map_err(|E| {
		format!("Failed to rename: {} -> {} ({})", Source, Target, E)
	})?;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileRenameNative",
		),
	)
}

/// Creates `Path` and any missing parent directories.
pub async fn Mkdir(Path: String) -> Result<Value, String> {
	tokio::fs::create_dir_all(&Path)
		.await
		.map_err(|E| format!("Failed to mkdir: {} ({})", Path, E))?;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileMkdirNative",
		),
	)
}

/// Copies `Source` to `Target`, creating the target parent directory first.
pub async fn Clone(Source: String, Target: String) -> Result<Value, String> {
	match std::path::Path::new(&Target).parent() {
		Some(Parent) => {
			if !Parent.as_os_str().is_empty() {
				tokio::fs::create_dir_all(Parent).await.map_err(|E| {
					format!(
						"Failed to create target dir {}: {}",
						Parent.display(),
						E
					)
				})?;
			}
		},

		None => {},
	}

	tokio::fs::copy(&Source, &Target).await.map_err(|E| {
		format!("Failed to clone: {} -> {} ({})", Source, Target, E)
	})?;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileCloneNative",
		),
	)
}

use serde_json::Value;
