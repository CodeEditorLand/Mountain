//! # LibraryMountain::ExtensionManagement::Profile: per-profile extension membership
//!
//! ## Contract
//!
//! - Models the per-profile extension membership manifest (`extensions.json`,
//!   the upstream `IExtensionsProfileScannerService` store): each profile owns
//!   one `extensions.json` (its `extensionsResource`) whose entries are
//!   `StoredProfileExtension { identifier { id, uuid? }, version, location,
//!   relativeLocation, metadata? }`. A user extension belongs to a profile when
//!   the profile's manifest lists it; built-ins belong to every profile.
//! - `Location::Profile_Extensions_Path`: resolves the manifest path from the
//!   wire `profileLocation` (the profile's `extensionsResource` URI: a plain
//!   path, `{ fsPath }`, `{ path }` or `vscode-userdata:`/`file:` URI).
//! - `Members::Scan`: reads the manifest entries (missing or malformed file is
//!   empty, matching the upstream `FILE_NOT_FOUND` skip).
//! - `Members::Add`: adds/replaces entries for an extension identity and
//!   version (upstream `addExtensionsToProfile`: same id+version replaces,
//!   other versions of the same id are dropped).
//! - `Members::Remove`: drops every entry for the given identifiers (upstream
//!   `removeExtensionsFromProfile`).
//! - `Members::Update_Metadata`: merges metadata fields into the matching
//!   id+version entry (upstream `updateMetadata`).
//! - `Members::Contains`: whether the manifest lists an identifier.
//! - `MUST` write the manifest in the upstream stored shape (JSON array; a
//!   `relativeLocation` leaf is also kept for an entry directly under the
//!   shared user extensions root) and write atomically.
//! - Refuses a malformed manifest by treating it as empty and a write error is
//!   logged and swallowed (mechanism: `match`, `dev_log!`).
//!
//! ## Limits
//!
//! - The manifest stores membership and metadata only; the extension files stay
//!   in the shared user extension root (`UserExtensionDirectory::Fn`), so a
//!   profile does not own a separate `extensions` directory here.
//! - `Location::Profile_Extensions_Path` is pure string/URI handling; it does
//!   not create directories or verify the profile exists.
//! - Entries whose `metadata` is absent stay absent; unknown keys are kept
//!   untouched.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

/// Resolve a profile's extensions manifest path from its wire location.
pub mod Location;

/// Read and write the per-profile extensions manifest entries.
pub mod Members;

#[cfg(test)]
mod Test;
