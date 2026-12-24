//! # LibraryMountain::IPC::DevLog::Support: tag and timestamp helpers
//!
//! Router for the dev-log support children; each child owns its contract.

#[path = "DebugOnce.rs"]
pub mod DebugOnce;

#[path = "IsBenignEnoent.rs"]
pub mod IsBenignEnoent;

#[path = "IsEnabled.rs"]
pub mod IsEnabled;

#[path = "IsShort.rs"]
pub mod IsShort;

#[path = "NowNano.rs"]
pub mod NowNano;

#[path = "SessionTimestamp.rs"]
pub mod SessionTimestamp;
