//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand::Write::Write: write executable wrapper
//!

/// Write the wrapper as a real executable file.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand) fn Fn(Target:&std::path::Path, Text:&str) -> std::io::Result<()> {
	use std::io::Write as _;

	let mut File = std::fs::File::create(Target)?;

	File.write_all(Text.as_bytes())?;

	drop(File);

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		std::fs::set_permissions(
			Target,
			std::fs::Permissions::from_mode(0o755),
		)?;
	}

	Ok(())
}
