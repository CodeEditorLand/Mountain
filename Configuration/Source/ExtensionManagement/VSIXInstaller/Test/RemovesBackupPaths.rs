//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Test::RemovesBackupPaths: RemovesBackupPaths

/// Backup cleanup removes a regular-file backup (a corrupt install slot) and a
/// directory backup alike, and a missing path is a no-op.
#[test]
fn removes_backup_files_and_directories() {

	let Root = std::env::temp_dir().join(format!(
		"land-vsix-remove-path-{}-{}",

		std::process::id(),

		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	));

	std::fs::create_dir_all(&Root).expect("create test root");

	let File = Root.join("backup-file");

	std::fs::write(&File, b"not a directory").expect("write file backup");

	let Dir = Root.join("backup-dir");

	std::fs::create_dir_all(Dir.join("nested"))
		.expect("create directory backup");

	std::fs::write(Dir.join("nested/package.json"), b"{}")
		.expect("seed directory backup");

	Remove_Path::Fn(&File);

	assert!(!File.exists());

	Remove_Path::Fn(&Dir);

	assert!(!Dir.exists());

	// Missing path: no panic, no-op.
	Remove_Path::Fn(&Root.join("missing"));

	let _ = std::fs::remove_dir_all(&Root);
}

/// Uninstall removes a directory install, a corrupt regular-file slot, and
/// treats an already-absent path as success.
#[test]
fn uninstalls_directory_file_slot_and_missing_path() {

	let Root = std::env::temp_dir().join(format!(
		"land-vsix-uninstall-{}-{}",

		std::process::id(),

		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0)
	));

	std::fs::create_dir_all(&Root).expect("create test root");

	let Dir = Root.join("publisher.ext-1.0.0");

	std::fs::create_dir_all(&Dir).expect("create install directory");

	std::fs::write(Dir.join("package.json"), b"{}").expect("seed install");

	let File = Root.join("publisher.ext-2.0.0");

	std::fs::write(&File, b"corrupt slot").expect("write regular-file slot");

	UninstallExtension::Fn(&Dir).expect("directory uninstall");

	assert!(!Dir.exists());

	UninstallExtension::Fn(&File).expect("regular-file slot uninstall");

	assert!(!File.exists());

	UninstallExtension::Fn(&Root.join("absent")).expect("absent path is ok");

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::ExtensionManagement::VSIXInstaller::Install::{
	Remove_Path,
	UninstallExtension,
};
