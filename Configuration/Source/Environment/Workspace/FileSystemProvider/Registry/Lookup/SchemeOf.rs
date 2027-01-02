//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::SchemeOf: returns the lowercased scheme when `Text` is a URI with a valid non-`file` scheme; `None` for a bare path or a `file:` URI

/// Returns the lowercased scheme when `Text` is a URI with a valid non-`file`
/// scheme; `None` for a bare path or a `file:` URI.
pub fn Fn(Text: &str) -> Option<String> {
	Hosted::URL::Scheme::Fn(Text).filter(|Scheme| Scheme != "file")
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
