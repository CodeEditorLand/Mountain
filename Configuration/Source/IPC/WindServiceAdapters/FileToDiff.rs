//! # Mountain::IPC::WindServiceAdapters::FileToDiff: diff target URI
//!
//! ## What this is
//!
//! Single diff target URI used by Wind's `--diff` launch flag, mirroring
//! `vscode.IDiffEditorInput::resource`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub file_uri:String,
}
