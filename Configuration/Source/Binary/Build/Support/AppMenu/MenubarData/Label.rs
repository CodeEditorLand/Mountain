//! # LibraryMountain::Binary::Build::Support::AppMenu::MenubarData::Label: menu label formatting
//!
//! ## Contract
//!
//! - `Mnemonic(Label)`: upstream `mnemonicMenuLabel`
//!   (`vs/base/common/labels.ts:418-424`): on macOS removes `(&&X)` and `&&`
//!   and keeps `&`; on Windows/Linux turns `&&` into `&` and `&` into `&&` (the
//!   native mnemonic escape).
//! - `Mnemonic_Mode(Mode, Label)` applies one explicit `MnemonicMode`;
//!   `Mnemonic` uses the running platform's mode (`Strip` on macOS, `Escape`
//!   elsewhere). `MnemonicMode::Literal` keeps upstream's
//!   `IMenubarNativeMenuItem` labels verbatim (`Hide Land`, `Quit Land`, `Bring
//!   All to Front`): upstream localizes them without a mnemonic marker, so no
//!   escape rewrites their text.
//! - `Menu(Label, Binding) -> (String, Option<String>)`: formats one menu item
//!   label and its native accelerator: a native binding with a translatable
//!   accelerator keeps the label and returns the accelerator; otherwise the
//!   binding label is appended as ` [label]` at the first `[`, exactly like
//!   upstream `withKeybinding`.
//! - `MUST` apply `Mnemonic` before appending the `[binding]` suffix so a
//!   mnemonic escape never rewrites the shortcut text.
//!
//! ## Limits
//!
//! - `Mnemonic` follows upstream's platform rules; `muda` on Linux may render
//!   the Windows/Linux `&` escape literally, which is the platform backend's
//!   text handling, not this owner's.

/// Applies upstream `mnemonicMenuLabel` for the running platform.
pub fn Mnemonic(Label: &str) -> String {
	#[cfg(target_os = "macos")]
	{
		Strip_Mnemonics(Label)
	}

	#[cfg(not(target_os = "macos"))]
	{
		Escape_Mnemonics(Label)
	}
}

/// Applies upstream `mnemonicMenuLabel` in one mnemonic mode.
pub fn Mnemonic_Mode(Mode: MnemonicMode, Label: &str) -> String {
	match Mode {
		MnemonicMode::Escape => Escape_Mnemonics(Label),

		MnemonicMode::Strip => Strip_Mnemonics(Label),

		MnemonicMode::Literal => Label.to_owned(),
	}
}

/// One mnemonic formatting choice: strip (macOS), escape (Windows/Linux) or
/// literal (the upstream native item labels without a mnemonic marker).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MnemonicMode {
	/// Remove macOS mnemonics.
	Strip,

	/// Turn `&` into the Windows/Linux mnemonic escape.
	Escape,

	/// Keep a label verbatim.
	Literal,
}

/// Formats one menu item label and its native accelerator.
pub fn Menu(
	Label: &str,

	Binding: Option<&MenubarKeybinding>,
) -> (String, Option<String>) {
	let Base = Mnemonic(Label);

	let Some(Binding) = Binding else {
		return (Base, None);
	};

	if Binding.Label.is_empty() {
		return (Base, None);
	}

	if Binding.Is_Native {
		if let Some(Accelerator) = super::Accelerator::Fn(Binding) {
			return (Base, Some(Accelerator));
		}
	}

	let Suffix = match Base.find('[') {
		Some(At) => format!("{} [{}]", &Base[..At], Binding.Label),

		None => format!("{} [{}]", Base, Binding.Label),
	};

	(Suffix, None)
}

/// macOS: drops `(&&X)` and `&&`, keeps `&`.
fn Strip_Mnemonics(Label: &str) -> String {
	let Chars: Vec<char> = Label.chars().collect();

	let mut Out = String::with_capacity(Label.len());

	let mut Index = 0usize;

	while Index < Chars.len() {
		let Current = Chars[Index];

		let Marker = Current == '('
			&& Index + 4 < Chars.len()
			&& Chars[Index + 1] == '&'
			&& Chars[Index + 2] == '&'
			&& (Chars[Index + 3].is_ascii_alphanumeric()
				|| Chars[Index + 3] == '_')
			&& Chars[Index + 4] == ')';

		if Marker {
			Index += 5;

			continue;
		}

		if Current == '&' && Index + 1 < Chars.len() && Chars[Index + 1] == '&'
		{
			Index += 2;

			continue;
		}

		Out.push(Current);

		Index += 1;
	}

	Out
}

/// Windows/Linux: `&&` becomes `&`, a single `&` becomes `&&`.
fn Escape_Mnemonics(Label: &str) -> String {
	let mut Out = String::with_capacity(Label.len());

	let mut Iter = Label.chars().peekable();

	while let Some(Current) = Iter.next() {
		if Current != '&' {
			Out.push(Current);

			continue;
		}

		match Iter.peek() {
			Some('&') => {
				Iter.next();

				Out.push('&');
			},

			_ => Out.push_str("&&"),
		}
	}

	Out
}

use super::MenubarKeybinding;
