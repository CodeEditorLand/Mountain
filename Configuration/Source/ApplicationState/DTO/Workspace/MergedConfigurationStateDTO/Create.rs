//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Create: Create

impl WorkspaceMergedConfigurationStateDTO {

	/// Creates a new `Struct` from a `serde_json::Value`.
	pub fn Create(Data:Value) -> Self { Self { Data } }
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO,
	dev_log,
};
