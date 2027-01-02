//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileExistsNative: reports whether `Arguments[0]` exists, propagating I/O errors
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: probes `Arguments[0]` through
//!   the typed local file-operation port and returns a JSON boolean.
//! - `MUST NOT` collapse I/O errors to `false`: errors propagate as
//!   `"file:exists I/O error for <path>: <error>"` (mechanism: `?` on
//!   `Result`).
//! - Refuses a missing path (`"Missing file path"`) as `Err(String)`
//!   (mechanism: `ok_or`/`Result`).
//!
//! ## Limits
//!
//! - Reports existence only; no metadata, type or permission detail.

/// Reports whether `Arguments[0]` exists, propagating I/O errors.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or the existence
/// probe fails.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Path =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing file path")?)?;

	// Propagate I/O errors (permission denied, broken symlink) rather than
	// returning false. unwrap_or(false) would make errors look like "not
	// found", causing VS Code to overwrite existing files it cannot read.
	let Port = Async::Adapter::New(Local::PortLocal::New());

	Ok(json!(Port.Exists(std::path::Path::new(&Path)).await.map_err(|E| {
		format!("file:exists I/O error for {}: {}", Path, E)
	})?))
}

use serde_json::{Value, json};

use Hosted::File::Port::{Async, Local};

use Hosted::File::Port::Async::PortAsync as _;

use crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg;
