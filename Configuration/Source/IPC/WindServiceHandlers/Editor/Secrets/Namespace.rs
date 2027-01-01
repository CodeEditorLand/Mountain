//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Secrets::Namespace: the workbench secret namespace
//!
//! ## Contract
//!
//! - `Const: &str`: the single `ExtensionIdentifier` namespace the workbench
//!   `ISecretStorageProvider` uses with `Common::Secret::Provider::Trait`. The
//!   OS keyring owner prefixes it with the application service name, so entries
//!   live under `<app>.workbench`.
//!
//! ## Limits
//!
//! - Does not enumerate namespaces: one namespace covers every workbench key
//!   (login accounts, sync tokens and extension secrets as `{ extensionId, key
//!   }`).

/// The workbench secret namespace in the OS keyring owner.
pub const Const: &str = "workbench";
