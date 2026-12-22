//! # GenericRequest::FileSystem: the file-system handlers
//!
//! ## Contract
//!
//! - Declares one module per file-system method; each handler builds its
//!   `GenericResponse` through `Ok::Fn` or `Err::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Copy`, `CreateDir`, `Delete`,
//!   `Err`, `Ok`, `ReadFile`, `ReadFileURI`, `Readdir`, `ReaddirURI`, `Rename`,
//!   `Stat`, `StatURI`, `WriteFile` and `WriteFileURI` own the handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CreateDir;

pub mod Copy;

pub mod Delete;

pub mod Err;

pub mod Ok;

pub mod ReadFile;

pub mod ReadFileURI;

pub mod Readdir;

pub mod ReaddirURI;

pub mod Rename;

pub mod Stat;

pub mod StatURI;

pub mod WriteFile;

pub mod WriteFileURI;
