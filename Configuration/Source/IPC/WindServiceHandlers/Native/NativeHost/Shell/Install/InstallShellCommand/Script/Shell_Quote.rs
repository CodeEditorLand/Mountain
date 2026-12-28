//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand::Script::Shell_Quote: POSIX shell quote

/// Quote one value for a POSIX shell word (single quotes, `'` escaped).
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand) fn Fn(
	Value:&str,
) -> String {

	format!("'{}'", Value.replace('\'', "'\\''"))
}
