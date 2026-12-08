//! Utilities for Wind handlers - one `pub fn Fn` per atomic file.
//! Shared-state modules (ApplicationRoot, LocalhostURL, UserdataDir,
//! RecentlyOpened) are directory modules; `#[path]` overrides are required
//! because the old .rs files still exist in the same directory.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
pub mod ApplicationRoot;

pub mod ChannelPriority;

pub mod FiddeeRoot;

pub mod JSONValueHelpers;

pub mod LocalhostURL;

pub mod MetadataEncoding;

pub mod PathExtraction;

pub mod RecentlyOpened;

pub mod UserdataDir;
