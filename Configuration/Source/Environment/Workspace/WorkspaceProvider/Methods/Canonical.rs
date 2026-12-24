//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Methods::Canonical: canonical URI and folder identity
//!
//! Router for the canonical-URI, folder-identity and will-file methods; each
//! child owns one method.

#[path = "AnnounceWorkspaceFolderIdentity.rs"]
pub mod AnnounceWorkspaceFolderIdentity;

#[path = "CanonicalUriForTrust.rs"]
pub mod CanonicalUriForTrust;

#[path = "ProvideCanonicalUri.rs"]
pub mod ProvideCanonicalUri;

#[path = "UnregisterCanonicalUriProvider.rs"]
pub mod UnregisterCanonicalUriProvider;

#[path = "RunWillFileOperation.rs"]
pub mod RunWillFileOperation;
