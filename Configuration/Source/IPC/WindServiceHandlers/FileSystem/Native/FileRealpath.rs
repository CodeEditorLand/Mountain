//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileRealpath
//!
//! ## What this is
//!
//! Wire method `file:realpath`: canonicalizes the path and emits a VS Code
//! `URIComponents` (`$mid: 1`) so the renderer reviver promotes it to a real
//! `URI` with `.fsPath`/`.with`.
//!
//! ## What it refuses
//!
//! - Canonicalization failures and a missing path argument: returned as error
//!   strings.

use serde_json::Value;

use crate::IPC::{
	URIComponents::FromFilePath::Fn as URIFromFilePath,
	WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Path = extract_path_from_arg(Arguments.get(0).ok_or("Missing path")?)?;

	let Canonical = tokio::fs::canonicalize(&Path)
		.await
		.map_err(|E| format!("Failed to realpath: {} ({})", Path, E))?;

	Ok(URIFromFilePath(Canonical.to_string_lossy()))
}
