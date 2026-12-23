//! # LibraryMountain::IPC::WindServiceHandlers::Utilities: shared handler utilities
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
//!   `utilities:pathExtraction`); moving them to `VSCode` would drop those
//!   rows when the registry is regenerated.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Holds the static application root path in a one-time slot.
pub mod ApplicationRoot;

/// Maps a wire command to an Echo scheduler lane.
pub mod ChannelPriority;

/// Resolves the user-scope dotfile root (`~/.fcd`).
pub mod FiddeeRoot;

/// Coerces serde `Value` arguments into typed scalars.
pub mod JSONValueHelpers;

/// Holds the localhost plugin base URL in a one-time slot.
pub mod LocalhostURL;

/// Builds the JSON-RPC payload forwarded to Cocoon from a wire argument list.
pub mod CocoonPayload;

/// Monotonic `<prefix>-<n>` identifier minting for UI notifications.
pub mod NewID;

/// Encodes `std::fs::Metadata` as VS Code's `IStat` wire shape.
pub mod MetadataEncoding;

/// Converts VS Code `URI` arguments to platform-native paths.
pub mod PathExtraction;

/// Decodes a file-write payload (string, byte array, `{ buffer }`) into bytes.
pub mod BufferBytes;

/// Persists recently-opened workspaces and files.
pub mod RecentlyOpened;

/// Holds the userdata base directory and its first-access scaffolding.
pub mod UserdataDir;
