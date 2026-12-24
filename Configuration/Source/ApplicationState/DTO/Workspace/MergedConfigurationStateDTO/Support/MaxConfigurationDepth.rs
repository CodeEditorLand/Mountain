//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Support::MaxConfigurationDepth: MaxConfigurationDepth

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::dev_log;

/// Maximum configuration depth to prevent stack overflow from deeply nested
/// paths
pub(in super::super) const Const:usize = 50;
