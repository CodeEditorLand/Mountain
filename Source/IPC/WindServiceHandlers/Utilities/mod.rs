//! Utilities for Wind handlers - one `pub fn Fn` per atomic file.
//! Shared-state modules (ApplicationRoot, LocalhostURL, UserdataDir,
//! RecentlyOpened) are directory modules; `#[path]` overrides are required
//! because the old .rs files still exist in the same directory.

#[path = "ApplicationRoot/mod.rs"]
pub mod ApplicationRoot;

pub mod ChannelPriority;

pub mod FiddeeRoot;

pub mod JSONValueHelpers;

#[path = "LocalhostURL/mod.rs"]
pub mod LocalhostURL;

pub mod MetadataEncoding;

pub mod PathExtraction;

#[path = "RecentlyOpened/mod.rs"]
pub mod RecentlyOpened;

#[path = "UserdataDir/mod.rs"]
pub mod UserdataDir;
