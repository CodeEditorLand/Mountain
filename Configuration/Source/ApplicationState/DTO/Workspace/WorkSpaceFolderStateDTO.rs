//! # LibraryMountain::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO: workspace folder state
//!
//! ## Contract
//!
//! - `New(<URI>, <Name>, <Index>) -> Result<Struct, String>`: validates URI,
//!   name and index.
//! - `UpdateName(<Name>) -> Result<(), String>`: replaces the display name
//!   within 256 bytes.
//! - `GetDisplayName() -> String`: returns `Name`, or the last URI path
//!   segment, or `"Untitled"`.
//! - `IsRoot() -> bool`: true when `Index == 0`.
//! - `FromPath(<FolderPath>, <Index>) -> Result<WorkSpaceFolderStateDTO,
//!   String>`: parses a folder URL, requires a directory-like URI, and derives
//!   the name from its last segment.
//! - Refuses an empty URI, a name over 256 bytes, an index of 100 or more, an
//!   invalid URL, and a URI that does not denote a directory (mechanism:
//!   `Result` with `String`).
//!
//! ## Limits
//!
//! - `GetDisplayName` returns `"Untitled"` when the URI has no last path
//!   segment and `Name` is empty.
//!
//! Implementation detail: `ExtractFolderName` is used only by `FromPath`.

/// A single folder that is part of the current workspace, compatible with
/// VS Code's WorkspaceFolder interface.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceWorkSpaceFolderStateDTORowType {
	/// The URI of the folder.
	#[serde(rename = "uri", alias = "uRI", with = "URLSerializationHelper")]
	pub URI: Url,

	/// The display name of the folder.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Name: String,

	/// The zero-based index of the folder in the workspace.
	pub Index: usize,
}

mod Support;

pub mod New;

pub mod UpdateName;

pub mod GetDisplayName;

pub mod IsRoot;

pub mod FromPath;

pub mod ExtractFolderName;

#[cfg(test)]
mod Test;

use serde::{Deserialize, Serialize};
use url::Url;
use Common::Utility::URLSerializationHelper;
