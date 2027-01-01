//! # LibraryMountain::Environment::Language::SecretProvider::Test: keyring first-use owner
//!
//! ## Contract
//!
//! - Proves `EnsureKeyringStore::Fn` selects the platform default store before
//!   keyring-core entries can be created, matches the platform store status,
//!   and is safe to call on every secret operation.

/// First use selects the platform store; after that, keyring-core entry
/// creation matches the platform store status and repeated calls stay no-ops.
#[test]
fn first_use_selects_default_store_and_is_idempotent() {

	EnsureKeyringStore::Fn();

	EnsureKeyringStore::Fn();

	let Status = keyring::Entry::store_status();

	assert_eq!(
		keyring_core::Entry::new("LibraryMountain.Test", "FirstUse").is_ok(),

		Status.is_ok(),

		"keyring-core entry creation must follow the platform store status"
	);
}

use super::EnsureKeyringStore;
