//! # LibraryMountain::IPC::WindServiceHandlers::GitHub: the GitHub host channels
//!
//! ## Contract
//!
//! - Declares the per-wire handlers for the stock `github` and
//!   `githubCredentials` shared-process channels: `acquireAnonymousClient`,
//!   `acquireClient`, `releaseClient`, `request`, `cancelRequest`,
//!   `resolveClient` and `getToken`.
//! - `Service` owns the lease table, the credential resolution over the
//!   existing authentication owner and the HTTP execution over the shared
//!   outbound client; each handler is a thin typed dispatch over that one
//!   owner.
//! - `MUST NOT` hold behaviour at this level: each child owns its wire
//!   contract.

/// `github:acquireAnonymousClient` handler.
pub mod AcquireAnonymousClient;

/// `github:acquireClient` handler.
pub mod AcquireClient;

/// `github:releaseClient` handler.
pub mod ReleaseClient;

/// `github:request` handler.
pub mod Request;

/// `github:cancelRequest` handler.
pub mod CancelRequest;

/// `githubCredentials:resolveClient` handler.
pub mod CredentialsResolveClient;

/// `githubCredentials:getToken` handler.
pub mod CredentialsGetToken;

/// Shared GitHub lease, credential and request owner.
pub mod Service;
