//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::GetBool: GetBool

impl WorkspaceMergedConfigurationStateDTO {
	/// Gets a boolean value from configuration with a default fallback.
	pub fn GetBool(&self, Section: &str, Default: bool) -> bool {
		self.GetValue(Some(Section)).as_bool().unwrap_or(Default)
	}
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO,
	dev_log,
};
