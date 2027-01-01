//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand::Write::Write: write executable wrapper

/// Write the wrapper as a real executable file.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand) fn Fn(
	Target: &std::path::Path,

	Text: &str,
) -> std::io::Result<()> {
	let mut File = std::fs::File::create(Target)?;

	File.write_all(Text.as_bytes())?;

	drop(File);

	#[cfg(unix)]
	{
		std::fs::set_permissions(
			Target,
			std::fs::Permissions::from_mode(0o755),
		)?;

		use std::os::unix::fs::PermissionsExt;
	}

	use std::io::Write as _;

	Ok(())
}
