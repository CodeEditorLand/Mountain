//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch: IPC server dispatch methods
//!
//! ## Categories
//!
//! - `Messaging` groups the core send/listen dispatch: `Send`, `On`, `Off`,
//!   `IncomingMessage` and `GetConnectionStats`.
//! - `Batch` groups compressed-batch and pooled sends: `SendCompressedBatch`,
//!   `CompressedBatch` and `SendWithPool`.
//! - `Security` groups secure sends and permission-bearing messages:
//!   `SendSecure`, `SecureMessage` and `MessageWithPermissions`.
//!
//! All categories are public and re-exported at this root, so every original
//! path (`Dispatch::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Messaging;

pub mod Batch;

pub mod Security;

pub use Messaging::*;

pub use Batch::*;

pub use Security::*;
