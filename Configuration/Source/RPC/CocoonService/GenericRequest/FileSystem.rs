//! # GenericRequest::FileSystem: the file-system handlers
//!
//! ## What this is
//!
//! One module per file-system method, each answering a `GenericResponse`
//! through the shared `Ok` and `Err` builders.
//!
//! ## What it refuses
//!
//! - A per-handler response shape: every handler builds its frame through
//!   `Ok::Fn` or `Err::Fn`, so the wire shape cannot drift between methods.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CreateDir;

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
