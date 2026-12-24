//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Handle::Read: read-only Handle handlers
//!
//! Router for the read-only handler children; each child owns one handler.

#[path = "HandleIsAvailable.rs"]
pub mod HandleIsAvailable;

#[path = "HandleRevListCount.rs"]
pub mod HandleRevListCount;

#[path = "HandleRevParse.rs"]
pub mod HandleRevParse;
