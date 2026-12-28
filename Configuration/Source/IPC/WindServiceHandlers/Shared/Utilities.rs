//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities: shared handler utilities
//!
//! ## Contract
//!
//! - `MUST` declare the shared-state modules `ApplicationRoot`, `LocalhostURL`,
//!   `UserdataDir` and `RecentlyOpened`, plus `BufferBytes`, `ChannelPriority`,
//!   `CocoonPayload`, `FiddeeRoot`, `JSONValueHelpers`, `MetadataEncoding`,
//!   `NewID` and `PathExtraction`.
//! - Each child owns one helper or one shared-state slot and its operations.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their helpers.
//! - `BufferBytes`, `JSONValueHelpers`, `MetadataEncoding` and `PathExtraction`
//!   stay in this index because they are registered ARRT utility wires
//!   (`HandlerRegistry.json` rows `utilities:bufferBytes`,
//!   `utilities:jSONValueHelpers`, `utilities:metadataEncoding` and
//!   `utilities:pathExtraction`); moving them to `VSCode` would drop those rows
//!   when the registry is regenerated.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Path;

pub mod Wire;

/// Best-effort sidecar notification submission under `ReactorBestEffort`.
#[cfg(feature = "ReactorBestEffort")]
pub mod ReactorNotify;

pub use Path::*;

pub use Wire::*;
