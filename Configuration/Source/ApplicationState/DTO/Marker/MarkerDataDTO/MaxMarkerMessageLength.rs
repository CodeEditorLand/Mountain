//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerDataDTO::MaxMarkerMessageLength: MaxMarkerMessageLength

/// Maximum message length for a marker
pub(crate) const Const:usize = 10_000;

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Marker::MarkerSeverity::Enum as MarkerSeverity;
