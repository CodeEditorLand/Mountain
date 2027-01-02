//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::CommandLine::SplitShellCommandLine: splits a Windows-style command line string into argv tokens, honouring single/double quotes and backslash escapes

/// Splits a Windows-style command line string into argv tokens, honouring
/// single/double quotes and backslash escapes. Used when a launch config's
/// `args` is a string instead of an array.
pub(crate) fn Fn(Text: &str) -> Vec<String> {
	let mut Args = Vec::new();

	let mut Current = String::new();

	let mut Quote: Option<char> = None;

	let mut HasToken = false;

	let mut Characters = Text.chars().peekable();

	while let Some(Character) = Characters.next() {
		if Character == '\\' {
			match Characters.peek().copied() {
				Some('"') | Some('\\') => {
					if let Some(Next) = Characters.next() {
						Current.push(Next);
					}

					HasToken = true;
				},

				_ => {
					Current.push('\\');

					HasToken = true;
				},
			}

			continue;
		}

		if Character == '"' || Character == '\'' {
			match Quote {
				Some(Open) if Open == Character => {
					Quote = None;

					HasToken = true;
				},

				None => {
					Quote = Some(Character);

					HasToken = true;
				},

				_ => {
					Current.push(Character);

					HasToken = true;
				},
			}

			continue;
		}

		if Character.is_whitespace() && Quote.is_none() {
			if HasToken || !Current.is_empty() {
				Args.push(std::mem::take(&mut Current));

				HasToken = false;
			}

			continue;
		}

		Current.push(Character);

		HasToken = true;
	}

	if HasToken || !Current.is_empty() {
		Args.push(Current);
	}

	Args
}
