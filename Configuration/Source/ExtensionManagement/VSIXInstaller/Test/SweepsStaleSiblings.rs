//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::SweepsStaleSiblings: SweepsStaleSiblings

/// Only stale hidden staging/backup siblings for the installed base name are
/// removed; the active install, other extensions and fresh leftovers stay.
#[test]
fn sweeps_only_stale_matching_siblings() {

	let Root = std::env::temp_dir().join(format!(
		"land-vsix-sweep-{}-{}",

		std::process::id(),

		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	));

	let Base = "publisher.extension-1.2.3";

	let StaleBackup = Root.join(format!(".{}.backup-1-2-3", Base));

	let StaleStaging = Root.join(format!(".{}.staging-1-2-4", Base));

	let FreshSibling = Root.join(format!(".{}.backup-1-2-5", Base));

	let OtherExtension = Root.join(".other.extension-1.2.3.backup-1-2-3");

	let ActiveInstall = Root.join(Base);

	for Directory in [
		&StaleBackup,

		&StaleStaging,

		&FreshSibling,

		&OtherExtension,

		&ActiveInstall,
	] {
		std::fs::create_dir_all(Directory).expect("create test directory");
	}

	std::fs::write(StaleBackup.join("package.json"), "{}")
		.expect("seed stale backup");

	SweepStaleSiblings::Fn(&Root, Base, std::time::Duration::ZERO);

	assert!(!StaleBackup.exists());

	assert!(!StaleStaging.exists());

	// A zero threshold sweeps every matching sibling, including a fresh one.
	assert!(!FreshSibling.exists());

	assert!(OtherExtension.exists());

	assert!(ActiveInstall.exists());

	std::fs::create_dir_all(&FreshSibling).expect("recreate fresh sibling");

	// A one-hour age threshold keeps a just-created sibling for a concurrent
	// install's rollback.
	SweepStaleSiblings::Fn(&Root, Base, std::time::Duration::from_secs(3600));

	assert!(FreshSibling.exists());

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::ExtensionManagement::VSIXInstaller::Install::SweepStaleSiblings;
