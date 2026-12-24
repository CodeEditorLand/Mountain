//! # GenericRequest::FileSystem: the file-system handlers
//!
//! ## Contract
//!
//! - Declares four category routers over one module per file-system method:
//!   `Read` (`ReadFile`, `ReadFileURI`, `Readdir`, `ReaddirURI`, `Stat`,
//!   `StatURI`), `Write` (`Copy`, `CreateDir`, `Delete`, `Rename`, `WriteFile`,
//!   `WriteFileURI`), `Provider` (`RegisterProvider`, `UnregisterProvider`,
//!   `ProviderForward`) and `Result` (`Ok`, `Err`); each handler builds its
//!   `GenericResponse` through `Result::Ok::Fn` or `Result::Err::Fn`.
//! - `RegisterProvider` and `UnregisterProvider` record/remove extension
//!   file-system providers in `Environment::FileSystemProvider::Registry`;
//!   `ProviderForward` shapes non-`file` scheme replies.
//! - Re-exports each category so `FileSystem::<Name>` keeps naming every
//!   handler module directly.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the category routers declare the
//!   children and the children own the handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Read and stat file-system handlers.
pub mod Read;

/// Write, copy, delete and rename file-system handlers.
pub mod Write;

/// Extension file-system provider registration and forwarding.
pub mod Provider;

/// Shared `GenericResponse` builders.
pub mod Result;

pub use Read::*;

pub use Write::*;

pub use Provider::*;

pub use Result::*;
