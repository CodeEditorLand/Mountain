//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::RegisterWithExtension: registers or replaces a provider for `Scheme`, recording the contributing extension identifier when known

/// Registers or replaces a provider for `Scheme`, recording the contributing
/// extension identifier when known.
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

	ExtensionIdentifier: Option<Value>,
) -> Result<Registration, String> {
	let Normalized = Scheme.trim().to_ascii_lowercase();

	if Normalized.is_empty() {
		return Err(
			"registerFileSystemProvider: scheme is required".to_string()
		);
	}

	if !ValidScheme(&Normalized) {
		return Err(format!(
			"registerFileSystemProvider: invalid scheme '{}'",
			Scheme
		));
	}

	if Normalized == "file" {
		return Err(
			"registerFileSystemProvider: the 'file' scheme is reserved for \
			 the host file system"
				.to_string(),
		);
	}

	let Entry = Registration {
		Capabilities,

		CaseSensitive: Capabilities & CapabilityPathCaseSensitive
			== CapabilityPathCaseSensitive,

		ExtensionIdentifier,

		Handle,

		ReadOnly: Capabilities & CapabilityReadonly == CapabilityReadonly,

		ReadOnlyMessage,

		Scheme: Normalized.clone(),

		SideCarIdentifier: match SideCarIdentifier.trim().is_empty() {
			true => DefaultSideCarIdentifier.to_string(),

			false => SideCarIdentifier.trim().to_string(),
		},
	};

	{
		let mut Guard = Registry.write();

		// Drop a stale handle mapping from a previous registration of this
		// scheme.
		let PreviousHandle =
			Guard.ByScheme.get(&Normalized).map(|Previous| Previous.Handle);

		if let Some(PreviousHandle) = PreviousHandle {
			if PreviousHandle != Handle {
				Guard.ByHandle.remove(&PreviousHandle);
			}
		}

		// A handle can only name one scheme; re-registering it moves it.
		if let Some(PreviousScheme) = Guard.ByHandle.get(&Handle).cloned() {
			if PreviousScheme != Normalized {
				Guard.ByScheme.remove(&PreviousScheme);
			}
		}

		Guard.ByHandle.insert(Handle, Normalized.clone());

		Guard.ByScheme.insert(Normalized, Entry.clone());
	}

	dev_log!(
		"provider-register",
		"[FileSystemProvider] registered scheme='{}' handle={} capabilities={}",
		Entry.Scheme,
		Entry.Handle,
		Entry.Capabilities
	);

	Ok(Entry)
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::{
	Environment::Workspace::FileSystemProvider::Registry::{
		Constants::{
			CapabilityPathCaseSensitive::Const as CapabilityPathCaseSensitive,
			CapabilityReadonly::Const as CapabilityReadonly,
			DefaultSideCarIdentifier::Const as DefaultSideCarIdentifier,
		},
		State::Registry::Const as Registry,
		Types::Registration::TypesRegistration as Registration,
	},
	dev_log,
};
use super::ValidScheme::Fn as ValidScheme;
