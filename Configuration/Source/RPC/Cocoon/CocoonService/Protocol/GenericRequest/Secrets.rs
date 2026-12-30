//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Secrets: secret-storage handlers
//!
//! ## Contract
//!
//! - Declares `Delete`, `DeletePassword`, `Get`, `GetPassword`, `SetPassword`
//!   and `Store`, one module per secret-storage request.
//! - Every handler delegates to `Common::Secret::Provider::Trait` under the
//!   workbench secret namespace (`Editor::Secrets::Namespace::Const`) with
//!   `Editor::Secrets::Key::Extension(extensionId, key)` keys, so legacy Cocoon
//!   generic requests read and write the same keyring entries as
//!   `context.secrets` and the `secrets:workbench` channel; the keyring owner
//!   is the one storage owner and this file cannot drift from it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Delete`, `DeletePassword`,
//!   `Get`, `GetPassword`, `SetPassword` and `Store` own secret storage.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Removes a stored secret.
pub mod Delete;

pub mod DeletePassword;

/// Reads a stored secret.
pub mod Get;

/// Reads a stored MainThread password as a raw string.
pub mod GetPassword;

/// Stores a MainThread password.
pub mod SetPassword;

/// Stores a secret value.
pub mod Store;
