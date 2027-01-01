//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Textfile::TextfileRead: read a text file from disk
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `textFile:read`; reads a text file verbatim from disk and returns its
//!   contents without registering a document.
//! - Refuses a missing or non-string path by returning `"textFile:read requires
//!   path as first argument"` and a read failure by returning `"textFile:read
//!   failed: ..."` (mechanism: `M!`/`Require` and `Result`).
//!
//! ## Limits
//!
//! - Does not mutate `Documents`; reads only UTF-8 text, so invalid UTF-8 is
//!   reported as a read failure.

/// Reads a UTF-8 text file from disk without touching the document registry.
///
/// # Errors
///
/// Returns an error string when the path argument is missing or not a string,
/// or when the file cannot be read as UTF-8 text.
pub async fn Fn(
	_runtime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Path = M!(
		Arguments
			|> First
			|> Texted
			|> Require("textFile:read requires path as first argument")
	)?;

	M!(tokio::fs::read_to_string(Path)
		.await
		.map(Value::String)
		|> Context("textFile:read failed"))
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
