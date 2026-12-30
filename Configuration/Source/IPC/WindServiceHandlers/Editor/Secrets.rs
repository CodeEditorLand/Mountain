//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Secrets: workbench secret-storage handlers
//!
//! ## Contract
//!
//! - Declares `Namespace`, `Key` and `Operations`; `Operations::SecretsWorkbench`
//!   handles the `secrets:workbench` wire through `Common::Secret::Provider::Trait`.
//! - `MUST` keep one workbench secret namespace: every value is stored under
//!   `Namespace::Const` (`workbench`) in the OS keyring owner; extension secrets
//!   use `Key::Extension::Fn(extensionId, key)` (the `{ extensionId, key }` JSON
//!   string `MainThreadSecretState` passes to `ISecretStorageService`).
//! - `MUST NOT` log a secret value: only the operation and key are logged
//!   (mechanism: `SecretsWorkbench` logs `Key`, never the value).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the handler and
//!   its key/namespace helpers.
//!
//! ## Surface descriptor projection
//!
//! - The channel row `secrets:workbench` projects to a `HostBoundaryIPC`
//!   `Stream`/request descriptor through `DeriveTransport::Transport::Project::
//!   SurfaceDescriptor`; this handler is its Mountain owner. The fold of the
//!   handler onto `Common::Surface::Runtime::{Surface, Bridge}` is recorded on
//!   task-52 (surface-migration-owner).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Secrets/Namespace.rs"]
pub mod Namespace;

#[path = "Secrets/Key.rs"]
pub mod Key;

#[path = "Secrets/Operations.rs"]
pub mod Operations;

pub use Operations::*;
