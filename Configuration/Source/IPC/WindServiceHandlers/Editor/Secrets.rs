//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Secrets: workbench secret-storage handlers
//!
//! ## Contract
//!
//! - Declares `Namespace`, `Key` and `Operations`;
//!   `Operations::SecretsWorkbench` handles the `secrets:workbench` wire
//!   through `Common::Secret::Provider::Trait`.
//! - `MUST` keep one workbench secret namespace: every value is stored under
//!   `Namespace::Const` (`workbench`) in the OS keyring owner; extension
//!   secrets use `Key::Extension::Fn(extensionId, key)` (the `{ extensionId,
//!   key }` JSON string `MainThreadSecretState` passes to
//!   `ISecretStorageService`).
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
//! - The `secrets:workbench` wire projects through
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor` to
//!   `HostBoundaryIPC:IPC.secrets:workbench` (`Command`), the prefix channel
//!   `HostBoundaryIPC:Channel.IPC/secrets` (`Stream`) and the handler row
//!   `WorkbenchService:Handler.secrets:workbench` (`RequestResponse`); this
//!   handler is the Mountain consumer. `Operations::SecretsWorkbench::Run`
//!   folds the handler onto `Common::Surface::Runtime::Bridge<RequestResponse>`
//!   (generated descriptor row + `JsonCodec` + `Surface::Execute`); the
//!   GenericNotification `storeSecret`/`deleteSecret` arms and the Track
//!   `CreateEffectForRequest::Secrets` fallback arms call the same `Run`
//!   helper, and the superseded GenericRequest secret handlers/routes are
//!   deleted (task-87).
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
