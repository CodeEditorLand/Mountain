//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand::Script::Wrapper_Text: wrapper script text

/// The wrapper script text: `exec` the executable with the caller's arguments.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Install::InstallShellCommand) fn Fn(
	ExePath:&str,
) -> String {

	format!("#!/bin/sh\nexec {} \"$@\"\n", super::Shell_Quote::Fn(ExePath))
}
