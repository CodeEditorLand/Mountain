//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Support::MaxBufferSize: MaxBufferSize

use serde::Deserialize;
use serde::Serialize;

/// Maximum buffer size per channel (prevents memory exhaustion)
/// Set to 10MB to prevent unbounded memory growth from excessive output
/// accumulation.
pub(in super::super) const Const:usize = 10_000_000;
