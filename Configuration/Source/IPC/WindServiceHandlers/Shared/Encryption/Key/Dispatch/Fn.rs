//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Key::Dispatch::Fn: process-wide encryption key

/// Returns the process-wide 256-bit encryption key.
///
/// # Errors
///
/// Returns `Err` when no machine-bound seed is available on this system so
/// callers can propagate the failure instead of encrypting with a predictable
/// constant.
pub fn Fn() -> Result<[u8; 32], String> {

	super::super::State::DerivedKey::Static
		.get_or_init(super::super::Derive::ComputeKey::Fn)
		.ok_or_else(|| {
			"encryption unavailable: machine ID lookup failed".to_string()
		})
}
