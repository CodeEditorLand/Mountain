//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Create: Create

impl Struct {
	/// Creates a new `Struct` from a `serde_json::Value`.
	pub fn Create(Data:Value) -> Self { Self { Data } }
}

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct;
