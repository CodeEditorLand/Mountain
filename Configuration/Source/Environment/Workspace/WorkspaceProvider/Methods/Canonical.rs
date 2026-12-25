//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::Canonical: canonical URI and folder identity
//!
//! Router for the canonical-URI, folder-identity and will-file methods; each
//! child owns one method.

#[path = "AnnounceWorkspaceFolderIdentity.rs"]
pub mod AnnounceWorkspaceFolderIdentity;

#[path = "CanonicalURIForTrust.rs"]
pub mod CanonicalURIForTrust;

#[path = "ProvideCanonicalURI.rs"]
pub mod ProvideCanonicalURI;

#[path = "UnregisterCanonicalURIProvider.rs"]
pub mod UnregisterCanonicalURIProvider;

#[path = "RunWillFileOperation.rs"]
pub mod RunWillFileOperation;
