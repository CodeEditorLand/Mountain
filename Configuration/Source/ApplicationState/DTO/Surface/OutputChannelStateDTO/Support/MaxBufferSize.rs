//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Support::MaxBufferSize: MaxBufferSize

/// Maximum buffer size per channel (prevents memory exhaustion)
/// Set to 10MB to prevent unbounded memory growth from excessive output
/// accumulation.
pub(crate) const Const:usize = 10_000_000;

use serde::Deserialize;
use serde::Serialize;
