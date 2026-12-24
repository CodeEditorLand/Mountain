//! # LibraryMountain::Binary::IPC::Workspace::WorkSpaceFolderCommand::WorkSpaceFolderPayload::ImplFrom: DTO conversion
//!
//! ## Contract
//!
//! - `From<&WorkSpaceFolderStateDTO> for Struct`: maps the DTO index, name and
//!   URI into the wire payload.
//!
//! ## Limits
//!
//! - Clones the name and stringifies the URI; no validation.

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use super::Struct;

impl From<&WorkSpaceFolderStateDTO> for Struct {
	fn from(Dto:&WorkSpaceFolderStateDTO) -> Self {
		Self { Index:Dto.Index, Name:Dto.Name.clone(), URI:Dto.URI.to_string() }
	}
}
