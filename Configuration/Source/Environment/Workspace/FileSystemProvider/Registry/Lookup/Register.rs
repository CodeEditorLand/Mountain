//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::Register: registers or replaces a provider for `Scheme`

/// Registers or replaces a provider for `Scheme`.
///
/// # Errors
///
/// Returns `Err` when `Scheme` is empty/invalid or is the reserved `file`
/// scheme.
pub fn Fn(
	Scheme: &str,

	Handle: u64,

	Capabilities: u64,

	ReadOnlyMessage: Option<Value>,

	SideCarIdentifier: &str,
) -> Result<Registration, String> {
	RegisterWithExtension(
		Scheme,
		Handle,
		Capabilities,
		ReadOnlyMessage,
		SideCarIdentifier,
		None,
	)
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::{
	Environment::Workspace::FileSystemProvider::Registry::Types::Registration::TypesRegistration as Registration,
	dev_log,
};
use super::RegisterWithExtension::Fn as RegisterWithExtension;
