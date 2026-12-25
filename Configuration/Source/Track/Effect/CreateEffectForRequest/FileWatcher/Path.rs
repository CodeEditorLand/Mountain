//! # CreateEffectForRequest::FileWatcher::Path: watch resource URI and path helpers
//!
//! ## Contract
//!
//! - `WatchResourceURI::Fn(&Value) -> String`: extracts a URI string from a
//!   watch resource (bare string or `URIComponents`), reconstructing
//!   `scheme://authority/path` when the ext-host object carries no `external`
//!   field.
//! - `PathOfURI::Fn(&str) -> String`: extracts the path component of a URI
//!   string (or returns the text itself when it carries no
//!   `scheme://authority`).
//! - `ChangeWithinRoot::Fn(&str, &str) -> bool`: whether a change path is the
//!   watch root or below it.
//!
//! ## Limits
//!
//! - Pure string helpers; they never touch the filesystem.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Watch resource URI reader.
#[path = "Path/WatchResourceURI.rs"]
pub mod WatchResourceURI;

/// URI path extractor.
#[path = "Path/PathOfURI.rs"]
pub mod PathOfURI;

/// Watch root containment check.
#[path = "Path/ChangeWithinRoot.rs"]
pub mod ChangeWithinRoot;
