//! # GenericRequest::FileSystem: the file-system handlers
//!
//! ## Contract
//!
//! - Declares one module per file-system method; each handler builds its
//!   `GenericResponse` through `Ok::Fn` or `Err::Fn`.
//! - `RegisterProvider` and `UnregisterProvider` record/remove extension
//!   file-system providers in `Environment::FileSystemProvider::Registry`;
//!   `ProviderForward` shapes non-`file` scheme replies.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Copy`, `CreateDir`, `Delete`,
//!   `Err`, `Ok`, `ProviderForward`, `ReadFile`, `ReadFileURI`, `Readdir`,
//!   `ReaddirURI`, `RegisterProvider`, `Rename`, `Stat`, `StatURI`,
//!   `UnregisterProvider`, `WriteFile` and `WriteFileURI` own the handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CreateDir;

pub mod Copy;

pub mod Delete;

pub mod Err;

pub mod Ok;

pub mod ProviderForward;

pub mod ReadFile;

pub mod ReadFileURI;

pub mod Readdir;

pub mod ReaddirURI;

pub mod RegisterProvider;

pub mod Rename;

pub mod Stat;

pub mod StatURI;

pub mod UnregisterProvider;

pub mod WriteFile;

pub mod WriteFileURI;
