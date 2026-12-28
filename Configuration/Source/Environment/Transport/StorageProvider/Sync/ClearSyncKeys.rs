//! # LibraryMountain::Environment::Transport::StorageProvider::Sync::ClearSyncKeys: drops the extension sync-key registry

/// Drops every extension-declared sync key recorded for the previous
/// extension-host session. Called when an extension host exits, is killed or a
/// fresh one is launched, so keys from a dead or replaced host cannot appear in
/// the next session's sync payloads before that host registers its own.
pub(crate) fn Fn() {
	let mut Guard = match SyncKeys().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.clear();
}

#[cfg(test)]
mod Test {
	use std::sync::Mutex;

	use super::Fn as ClearSyncKeys;

	use super::super::{
		RegisteredSyncKeys::Fn as RegisteredSyncKeys, SyncKeys::Fn as SyncKeys,
	};

	static TestLock:Mutex<()> = Mutex::new(());

	fn RegistryKey(IsGlobalScope:bool, ExtensionID:&str) -> String {
		super::super::SyncRegistryKey::Fn(IsGlobalScope, ExtensionID)
	}

	#[test]
	fn clear_drops_every_registered_extension_and_allows_reregistration() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		let GlobalExtension = "test-clear-sync-keys.global";
		let WorkSpaceExtension = "test-clear-sync-keys.workspace";

		SyncKeys()
			.lock()
			.expect("sync key registry")
			.insert(
				RegistryKey(true, GlobalExtension),
				vec!["test-clear-sync-keys:one".to_string()],
			);

		SyncKeys()
			.lock()
			.expect("sync key registry")
			.insert(
				RegistryKey(false, WorkSpaceExtension),
				vec!["test-clear-sync-keys:two".to_string()],
			);

		ClearSyncKeys();

		assert!(
			!RegisteredSyncKeys(true)
				.iter()
				.any(|Key| Key == "test-clear-sync-keys:one")
		);

		assert!(
			!RegisteredSyncKeys(false)
				.iter()
				.any(|Key| Key == "test-clear-sync-keys:two")
		);

		// A reattached host registers its own keys after the reset.
		SyncKeys()
			.lock()
			.expect("sync key registry")
			.insert(
				RegistryKey(true, GlobalExtension),
				vec!["test-clear-sync-keys:three".to_string()],
			);

		assert!(
			RegisteredSyncKeys(true)
				.iter()
				.any(|Key| Key == "test-clear-sync-keys:three")
		);

		ClearSyncKeys();
	}

	#[test]
	fn clearing_an_empty_registry_is_a_no_op() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		ClearSyncKeys();

		ClearSyncKeys();

		assert!(
			!RegisteredSyncKeys(true)
				.iter()
				.any(|Key| Key == "test-clear-sync-keys:one")
		);
	}
}

use super::SyncKeys::Fn as SyncKeys;
