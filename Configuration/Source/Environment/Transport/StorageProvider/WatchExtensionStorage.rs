//! # LibraryMountain::Environment::Transport::StorageProvider::WatchExtensionStorage: shared extension storage watch registry
//!
//! ## Contract
//!
//! - `Watch(SideCarIdentifier, ExtensionID)` records that the extension host
//!   for `SideCarIdentifier` has initialized shared extension storage under
//!   `ExtensionID`; an empty id is ignored.
//! - `Contains(SideCarIdentifier, ExtensionID) -> bool` reports whether that
//!   sidecar has registered the extension id for shared-storage notifications.
//! - Both operations are thread-safe and key the registry by sidecar and
//!   extension id, so separate sidecars or windows cannot over-notify each
//!   other.
//!
//! ## Limits
//!
//! - The registry is process-wide in-memory state; it is not persisted across
//!   restarts.
//! - Only shared/global extension storage is watched. Workspace-scoped storage
//!   never sends `ExtHostStorage$acceptValue`.
//! - All current callers use `DefaultSideCarIdentifier`; a future multi-sidecar
//!   host can pass its own identifier without changing the registry.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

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

fn ComposeWatchKey(SideCarIdentifier:&str, ExtensionID:&str) -> String {
	format!("{SideCarIdentifier}\u{1f}{ExtensionID}")
}

#[cfg(test)]
mod Test {
	use super::{Contains, Watch};

	#[test]
	fn watch_is_scoped_by_sidecar_and_extension_id() {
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
}
