//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::ValidScheme: returns whether `Scheme` has valid URI-scheme syntax; delegates to `Common::URI::Scheme::Validate::SchemeSyntax`

/// Returns whether `Scheme` has valid URI-scheme syntax; delegates to
/// `Common::URI::Scheme::Validate::SchemeSyntax`.
pub(crate) fn Fn(Scheme: &str) -> bool {
	Common::URI::Scheme::Validate::SchemeSyntax(Scheme)
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::{
	Environment::Workspace::FileSystemProvider::Registry::State::Registry::Const as Registry,
	dev_log,
};
