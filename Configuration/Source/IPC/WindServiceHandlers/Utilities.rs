//! # Mountain::IPC::WindServiceHandlers::Utilities: shared handler utilities
//!
//! ## What this is
//!
//! Utilities for Wind handlers (one `pub fn Fn` per atomic file): shared-state
//! modules `ApplicationRoot`, `LocalhostURL`, `UserdataDir` and
//! `RecentlyOpened` (directory modules requiring `#[path]` overrides because
//! the old `.rs` files still exist alongside), plus `ChannelPriority`,
//! `FiddeeRoot`, `JSONValueHelpers`, `MetadataEncoding` and `PathExtraction`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   helpers.
//! Schema index: this file declares its children and holds no definition of its
//! own.
pub mod ApplicationRoot;

pub mod ChannelPriority;

pub mod FiddeeRoot;

pub mod JSONValueHelpers;

pub mod LocalhostURL;

/// Builds the JSON-RPC payload forwarded to Cocoon from a wire argument list.
pub mod CocoonPayload;

/// Monotonic `<prefix>-<n>` identifier minting for UI notifications.
pub mod NewID;

pub mod MetadataEncoding;

pub mod PathExtraction;

pub mod RecentlyOpened;

pub mod UserdataDir;
