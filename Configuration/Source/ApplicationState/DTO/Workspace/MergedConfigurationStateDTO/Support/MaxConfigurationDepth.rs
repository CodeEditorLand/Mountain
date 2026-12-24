//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::MaxConfigurationDepth: MaxConfigurationDepth

/// Maximum configuration depth to prevent stack overflow from deeply nested
/// paths
pub(crate) const Const:usize = 50;

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;
