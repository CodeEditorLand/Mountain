//! # LibraryMountain::Environment::Transport::StorageProvider::WatchExtensionStorage: shared extension storage watch registry
//!
//! ## Contract
//!
//! - `Watch(SideCarIdentifier, ExtensionID)` records that the extension host
//!   for `SideCarIdentifier` has initialized shared extension storage under
//!   `ExtensionID`; an empty id is ignored.
//! - `Contains(SideCarIdentifier, ExtensionID) -> bool` reports whether that
//!   sidecar has registered the extension id for shared-storage notifications.
//! - `Clear()` drops every watched extension registration. Called when an
//!   extension-host session exits or a fresh one is launched, so registrations
//!   from a dead or replaced host never over-notify the next session.
//! - Both operations are thread-safe and key the registry by sidecar and
//!   extension id, so separate sidecars or windows cannot over-notify each
//!   other.
//!
//! ## Limits
//!
//! - The registry is process-wide in-memory state; it is not persisted across
//!   restarts and does not survive an extension-host exit, kill or relaunch.
//! - Only shared/global extension storage is watched. Workspace-scoped storage
//!   never sends `ExtHostStorage$acceptValue`.
//! - All current callers use `DefaultSideCarIdentifier`; a future multi-sidecar
//!   host can pass its own identifier without changing the registry.

use std::{
	collections::HashSet,
	sync::{Mutex, OnceLock},
};

/// Sidecar identifier of the extension host served by Mountain today.
pub(crate) const DefaultSideCarIdentifier:&str = "cocoon-main";

static WatchedExtensions:OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

/// Records one shared extension storage id as watched for a sidecar.
pub(crate) fn Watch(SideCarIdentifier:&str, ExtensionID:&str) {
	if ExtensionID.is_empty() {
		return;
	}

	let Key = ComposeWatchKey(SideCarIdentifier, ExtensionID);

	let Registry = WatchedExtensions.get_or_init(|| Mutex::new(HashSet::new()));

	let mut Guard = match Registry.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	let _ = Guard.insert(Key);
}

/// Reports whether a sidecar registered the extension id for shared storage
/// notifications.
pub(crate) fn Contains(SideCarIdentifier:&str, ExtensionID:&str) -> bool {
	if ExtensionID.is_empty() {
		return false;
	}

	let Key = ComposeWatchKey(SideCarIdentifier, ExtensionID);

	let Registry = WatchedExtensions.get_or_init(|| Mutex::new(HashSet::new()));

	let Guard = match Registry.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.contains(&Key)
}

/// Drops every watched extension registration recorded for the previous
/// extension-host session. A missing or poisoned registry is treated as empty,
/// so a reset during teardown never fails or leaves stale entries behind.
pub(crate) fn Clear() {
	let Registry = WatchedExtensions.get_or_init(|| Mutex::new(HashSet::new()));

	let mut Guard = match Registry.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.clear();
}

fn ComposeWatchKey(SideCarIdentifier:&str, ExtensionID:&str) -> String {
	format!("{SideCarIdentifier}\u{1f}{ExtensionID}")
}

#[cfg(test)]
mod Test {
	use std::sync::Mutex;

	use super::{Clear, Contains, Watch};

	/// Serializes tests that share the process-wide registry.
	static TestLock:Mutex<()> = Mutex::new(());

	#[test]
	fn watch_is_scoped_by_sidecar_and_extension_id() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		let SideCar = "test-sidecar-watch-scope";

		assert!(!Contains(SideCar, "publisher.extension"));

		Watch(SideCar, "publisher.extension");

		assert!(Contains(SideCar, "publisher.extension"));

		assert!(!Contains("other-sidecar", "publisher.extension"));

		assert!(!Contains(SideCar, "publisher.other"));

		assert!(!Contains(SideCar, ""));

		assert!(!Contains("", "publisher.extension"));

		Watch(SideCar, "");

		assert!(!Contains(SideCar, ""));
	}

	#[test]
	fn watch_is_thread_safe() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		let SideCar = "test-sidecar-thread-safe";

		let Handles:Vec<_> = (0..8)
			.map(|Index| {
				let Name = format!("publisher.extension{Index}");

				std::thread::spawn(move || {
					Watch(SideCar, &Name);

					assert!(Contains(SideCar, &Name));
				})
			})
			.collect();

		for Handle in Handles {
			Handle.join().expect("watch thread");
		}

		for Index in 0..8 {
			assert!(Contains(SideCar, &format!("publisher.extension{Index}")));
		}
	}

	#[test]
	fn ordinary_and_leaked_storage_keys_are_not_watched() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		let SideCar = "test-sidecar-ordinary-keys";

		Watch(SideCar, "vscode.github");

		for Key in [
			"workbench.activityBar.location",
			"workbench.panel.alignment",
			"releaseNotes/lastVersion",
			"storage.serviceMachineId",
			"branchProtection:file:///d%3A/example",
		] {
			assert!(!Contains(SideCar, Key), "{Key}");
		}
	}

	#[test]
	fn clear_drops_every_watched_extension_for_a_fresh_session() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		let SideCar = "test-sidecar-clear-fresh-session";

		Watch(SideCar, "publisher.first");

		Watch(SideCar, "publisher.second");

		assert!(Contains(SideCar, "publisher.first"));

		assert!(Contains(SideCar, "publisher.second"));

		Clear();

		assert!(!Contains(SideCar, "publisher.first"));

		assert!(!Contains(SideCar, "publisher.second"));

		// A reattached host can register again after the reset.
		Watch(SideCar, "publisher.third");

		assert!(Contains(SideCar, "publisher.third"));

		assert!(!Contains(SideCar, "publisher.first"));

		Clear();
	}

	#[test]
	fn reattach_after_clear_sees_no_stale_registrations() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		let SideCar = "test-sidecar-reattach";

		// Attach: the first host initializes shared storage for one extension.
		Watch(SideCar, "publisher.old-host");

		assert!(Contains(SideCar, "publisher.old-host"));

		// Detach: the host exits and the registry is cleared.
		Clear();

		// Reattach: the new host has not watched anything yet.
		assert!(!Contains(SideCar, "publisher.old-host"));

		Watch(SideCar, "publisher.new-host");

		assert!(Contains(SideCar, "publisher.new-host"));

		assert!(!Contains(SideCar, "publisher.old-host"));

		Clear();
	}

	#[test]
	fn clearing_an_empty_registry_is_a_no_op() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		let SideCar = "test-sidecar-clear-empty";

		Clear();

		Clear();

		assert!(!Contains(SideCar, "publisher.extension"));

		Watch(SideCar, "publisher.extension");

		assert!(Contains(SideCar, "publisher.extension"));

		Clear();
	}

	#[test]
	fn clear_is_thread_safe_against_watchers() {
		let _Guard = TestLock.lock().unwrap_or_else(|Error| Error.into_inner());

		let SideCar = "test-sidecar-clear-thread-safe";

		let Handles:Vec<_> = (0..8)
			.map(|Index| {
				let Name = format!("publisher.extension{Index}");

				std::thread::spawn(move || {
					for _ in 0..32 {
						Watch(SideCar, &Name);

						let _ = Contains(SideCar, &Name);

						Clear();
					}
				})
			})
			.collect();

		for Handle in Handles {
			Handle.join().expect("clear thread");
		}

		Clear();

		assert!(!Contains(SideCar, "publisher.extension0"));
	}
}
