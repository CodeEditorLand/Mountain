//! # Mountain::ApplicationState::DTO::WorkSpaceFolderStateDTO: workspace folder state
//!
//! ## Contract
//!
//! - `New(<URI>, <Name>, <Index>) -> Result<WorkSpaceFolderStateDTO, String>`:
//!   validates URI, name and index.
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

use serde::{Deserialize, Serialize};
use url::Url;
use Common::Utility::URLSerializationHelper;

/// Maximum folder name length
const MaxFolderNameLength:usize = 256;

/// Maximum number of folders in a workspace
const MaxWorkspaceFolders:usize = 100;

/// A single folder that is part of the current workspace, compatible with
/// VS Code's WorkspaceFolder interface.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkSpaceFolderStateDTO {
	/// The URI of the folder.
	#[serde(rename = "uri", with = "URLSerializationHelper")]
	pub URI:Url,

	/// The display name of the folder.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Name:String,

	/// The zero-based index of the folder in the workspace.
	pub Index:usize,
}

impl WorkSpaceFolderStateDTO {
	/// Creates a new `WorkSpaceFolderStateDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when the URI is empty, the name exceeds 256 bytes, or
	/// the index is 100 or more.
	pub fn New(URI:Url, Name:String, Index:usize) -> Result<Self, String> {
		// Validate URI is not empty
		if URI.as_str().is_empty() {
			return Err("URI cannot be empty".to_string());
		}

		// Validate name length
		if Name.len() > MaxFolderNameLength {
			return Err(format!(
				"Folder name exceeds maximum length of {} bytes",
				MaxFolderNameLength
			));
		}

		// Validate index range
		if Index >= MaxWorkspaceFolders {
			return Err(format!(
				"Folder index {} exceeds maximum workspace folders count of {}",
				Index, MaxWorkspaceFolders
			));
		}

		Ok(Self { Index, Name, URI })
	}

	/// Updates the name with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Name` exceeds 256 bytes.
	pub fn UpdateName(&mut self, Name:String) -> Result<(), String> {
		if Name.len() > MaxFolderNameLength {
			return Err(format!(
				"Folder name exceeds maximum length of {} bytes",
				MaxFolderNameLength
			));
		}

		self.Name = Name;

		Ok(())
	}

	/// Gets the folder name as a human-readable string.
	/// Returns the name if present, otherwise extracts from URI.
	pub fn GetDisplayName(&self) -> String {
		if !self.Name.is_empty() {
			self.Name.clone()
		} else {
			// Extract folder name from URI
			self.URI
				.path_segments()
				.and_then(|Segments| Segments.last())
				.unwrap_or("Untitled")
				.to_string()
		}
	}

	/// Checks if this is the root folder (index 0).
	pub fn IsRoot(&self) -> bool { self.Index == 0 }

	/// Creates a new instance from a folder URL string.
	///
	/// # Errors
	///
	/// Returns an error when the URL cannot be parsed, does not denote a
	/// directory, or fails `New` validation.
	pub fn FromPath(FolderPath:&str, Index:usize) -> Result<Self, String> {
		let URI = M!(Url::parse(FolderPath) |> Context("Invalid folder path"))?;

		// Check if the URI represents a directory by checking if it ends with a
		// slash or if the file path exists and is a directory
		let IsDirectory = URI.path().ends_with('/')
			|| (URI.scheme() == "file"
				&& URI.to_file_path().map_or(false, |p| p.is_dir()));

		M!(Guard(
			IsDirectory,
			"URI does not represent a directory".to_string()
		));

		let Name = Self::ExtractFolderName(&URI);

		Self::New(URI, Name, Index)
	}

	/// Extracts the folder name from a URI.
	fn ExtractFolderName(URI:&Url) -> String {
		URI.path_segments()
			.and_then(|Segments| Segments.last())
			.map(String::from)
			.unwrap_or_else(|| "Untitled".to_string())
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Creating a folder DTO with a valid URI, short name and index 0 succeeds.
	#[test]
	fn test_creation_success() {
		let URI = Url::parse("file:///workspace/project").unwrap();

		let dto =
			WorkSpaceFolderStateDTO::New(URI.clone(), "project".to_string(), 0);

		assert!(dto.is_ok());

		assert_eq!(dto.unwrap().Name, "project");
	}

	/// A folder name longer than 256 bytes is refused.
	#[test]
	fn test_invalid_name_length() {
		let URI = Url::parse("file:///workspace/project").unwrap();

		let LongName = "a".repeat(257);

		let dto = WorkSpaceFolderStateDTO::New(URI, LongName, 0);

		assert!(dto.is_err());
	}

	/// A folder index of 100 is refused.
	#[test]
	fn test_invalid_index() {
		let URI = Url::parse("file:///workspace/project").unwrap();

		let dto = WorkSpaceFolderStateDTO::New(URI, "project".to_string(), 100);

		assert!(dto.is_err());
	}
}
