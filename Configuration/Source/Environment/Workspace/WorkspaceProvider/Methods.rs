//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods: workspace provider methods
//!
//! ## Categories
//!
//! - `Canonical` groups the canonical-URI, folder-identity and will-file
//!   methods: `AnnounceWorkspaceFolderIdentity`, `CanonicalURIForTrust`,
//!   `ProvideCanonicalURI`, `UnregisterCanonicalURIProvider` and
//!   `RunWillFileOperation`.
//! - `EditSession` groups the edit-session identity methods:
//!   `GetEditSessionIdentifier`, `MatchEditSessionIdentity`,
//!   `WillCreateEditSessionIdentity` and
//!   `UnregisterEditSessionIdentityProvider`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Methods::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Canonical;

pub mod EditSession;

pub use Canonical::*;

pub use EditSession::*;
