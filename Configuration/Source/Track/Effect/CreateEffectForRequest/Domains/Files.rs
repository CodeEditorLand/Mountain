//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Domains::Files: file domains
//!
//! ## Contract
//!
//! - Declares `FileSystem`, `FileWatcher`, `Documents` and `Storage`, each
//!   read from its thin `<Root>/<Name>.rs` router.
//!
//! ## Limits
//!
//! - This router holds no logic; the domain modules own their predicates and
//!   handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// File system effect constructors.
#[path = "../FileSystem.rs"]
pub mod FileSystem;

/// File watcher effect constructors.
#[path = "../FileWatcher.rs"]
pub mod FileWatcher;

/// Documents effect constructors.
#[path = "../Documents.rs"]
pub mod Documents;

/// Storage effect constructors.
#[path = "../Storage.rs"]
pub mod Storage;
