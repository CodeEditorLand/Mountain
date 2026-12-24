//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Create: Create

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct;

impl Struct {
	/// Creates a new `Struct` from a `serde_json::Value`.
	pub fn Create(Data:Value) -> Self { Self { Data } }
}
