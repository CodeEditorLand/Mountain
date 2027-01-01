//! # LibraryMountain::IPC::WindServiceAdapters::Types::FileToDiff: diff target URI
//!
//! ## Contract
//!
//! - `TypesFileToDiff`: single diff target URI used by Wind's `--diff` launch flag,
//!   mirroring `vscode.IDiffEditorInput::resource`.
//! - `MUST` keep `file_uri` as the serde wire key (mechanism: derived
//!   `Serialize` / `Deserialize` with no rename).
//!
//! ## Limits
//!
//! - Does not validate or resolve the URI.

/// One diff target URI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypesFileToDiff {

	/// URI of the file shown in the diff editor.
	pub file_uri:String,
}

use serde::{Deserialize, Serialize};
