//! # LibraryMountain::Environment::Language::SecretProvider::EnsureKeyringStore: select the platform keyring store on first secret use
//!
//! ## Contract
//!
//! - `Fn()`: selects the platform credential store once per process through
//!   `keyring::Entry::store_status()` and announces the outcome once through
//!   the `lifecycle` dev-log tag (success: native store initialized; failure:
//!   warning that secret operations fall back to their keyring error path).
//! - `MUST` run before the first `keyring_core::Entry::new` call: keyring-core
//!   requires a default store before entries can be created or looked up.
//!   `GetSecret`, `StoreSecret` and `DeleteSecret` call this owner on every
//!   invocation, so the first secret operation performs the selection and later
//!   calls are no-ops (mechanism: `std::sync::Once` around the announcement and
//!   the keyring crate's own one-time store selection).
//! - Idempotent and thread-safe: concurrent first callers block until the
//!   selection completes, so no caller reaches `Entry::new` before the store is
//!   selected.
//!
//! ## Limits
//!
//! - Does not create, read or write credentials and does not change the
//!   error/fallback handling of the secret operations themselves.

/// Selects the platform keyring default store on first secret use.
pub(crate) fn Fn() {

	static Announced:Once = Once::new();

	Announced.call_once(|| {
		match keyring::Entry::store_status() {
			Ok(()) => {
				dev_log!(
					"lifecycle",

					"[SecretProvider] [Keyring] Native store initialized for \
				 secret management"
				)
			},

			Err(Error) => {
				dev_log!(
					"lifecycle",

					"warn: [SecretProvider] [Keyring] Failed to initialize native \
				 store ({}); secret operations will fall back to no-op",
					Error
				)
			},
		}
	});
}

use std::sync::Once;

use crate::dev_log;
