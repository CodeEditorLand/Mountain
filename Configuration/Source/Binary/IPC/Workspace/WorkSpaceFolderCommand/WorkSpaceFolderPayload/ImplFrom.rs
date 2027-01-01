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

impl From<&WorkSpaceFolderStateDTO>
	for WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType
{
	fn from(DTO: &WorkSpaceFolderStateDTO) -> Self {
		Self {
			Index: DTO.Index,

			Name: DTO.Name.clone(),

			URI: DTO.URI.to_string(),
		}
	}
}

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;
use super::WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType;
