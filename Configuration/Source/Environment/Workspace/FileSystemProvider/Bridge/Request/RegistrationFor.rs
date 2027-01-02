//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Request::RegistrationFor: returns the registration for `Scheme`, or the unsupported-scheme reason

/// Returns the registration for `Scheme`, or the unsupported-scheme reason.
pub fn Fn(Scheme: &str) -> Result<Registration, String> {
	Registry::Lookup(Scheme)
		.ok_or_else(|| Registry::UnsupportedSchemeMessage(Scheme))
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use super::super::super::Registry::{self, Registration};
