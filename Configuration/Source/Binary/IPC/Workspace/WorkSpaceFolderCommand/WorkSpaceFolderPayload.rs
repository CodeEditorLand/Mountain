//! # LibraryMountain::Binary::IPC::Workspace::WorkSpaceFolderCommand::WorkSpaceFolderPayload: folder payload
//!
//! ## Contract
//!
//! - `WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType`: JSON-serialisable
//!   record returned to Sky for every folder in the set.
//!
//! ## Limits
//!
//! - Carries data only; conversion from `WorkSpaceFolderStateDTO` lives in
//!   `ImplFrom`.

pub mod ImplFrom;

/// JSON-serialisable record returned to Sky for every folder in the set.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType {
	/// Directory URL (`file://...`) for the folder.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// Display name (last path component, or the raw input as fallback).
	pub Name: String,

	/// Zero-based position of the folder in the open set.
	pub Index: usize,
}

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod Test;
