//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::CommandLine::HasCommandArguments: whether shell arguments already select a one-shot command that appending shell-integration switches would corrupt

/// Whether shell arguments already select a one-shot command (so appending
/// shell-integration switches such as PowerShell's `-NoExit -Command ...` or
/// bash's `--init-file` would corrupt the command line).
pub(crate) fn Fn(Arguments: &[String]) -> bool {
	Arguments.iter().any(|Argument| {
		let Lower = Argument.to_ascii_lowercase();

		matches!(
			Lower.as_str(),
			"-file"
				| "-command"
				| "-encodedcommand"
				| "-c"
				| "-e"
				| "/c"
				| "/k"
				| "--command"
				| "-cmd"
		) || Lower.starts_with("-command:")
			|| Lower.starts_with("-file:")
	})
}
