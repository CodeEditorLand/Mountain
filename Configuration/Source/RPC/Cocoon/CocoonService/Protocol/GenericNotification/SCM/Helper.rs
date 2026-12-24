//! # LibraryMountain::RPC::Cocoon::CocoonService::Protocol::GenericNotification::SCM::Helper: shared SCM helpers
//!
//! ## Contract
//!
//! - Declares the shared helper modules used by the SCM handler children:
//!   `TextField`, `OptionalNumberField`, `HandleFor`, `BuildURLFromComponents`,
//!   `ResolveRootURI` and `PersistGroupMarkers`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.

/// Reads the first present string field among `Keys`.
pub(super) mod TextField;

/// Reads the first present numeric field among `Keys`.
pub(super) mod OptionalNumberField;

/// Derives a stable provider handle from an identifier.
pub(super) mod HandleFor;

/// Rebuilds a URL string from VS Code URI components.
pub(super) mod BuildURLFromComponents;

/// Resolves a `rootUri`/`root_uri` value to a string.
pub(super) mod ResolveRootURI;

/// Replaces a provider group's marker resources.
pub(super) mod PersistGroupMarkers;
