//! # LibraryMountain::Binary::Host::DeepLink::Register::RegisterWindows: Windows registry keys
//!
//! ## Contract
//!
//! - `Fn(<Scheme>, <Exe>) -> Result<(), String>`: writes
//!   `HKCU\Software\Classes\<scheme>`, its `URL Protocol` value and
//!   `...\shell\open\command` pointing at `<Exe> "%1"` through `reg.exe add`.
//!
//! ## Limits
//!
//! - Per-user only; `reg.exe` failures return `Err(String)`.

/// Writes the per-user registry keys for one scheme.
pub(super) fn Fn(Scheme:&str, Exe:&std::path::Path) -> Result<(), String> {

	let Root = format!("HKCU\\Software\\Classes\\{}", Scheme);

	let CommandKey = format!("{}\\shell\\open\\command", Root);

	let Command = format!("\"{}\" \"%1\"", Exe.display());

	RunReg::Fn(&[
		"add",

		&Root,

		"/ve",

		"/t",

		"REG_SZ",

		"/d",

		&format!("URL:{} Protocol", Scheme),

		"/f",
	])?;

	RunReg::Fn(&[
		"add",

		&Root,

		"/v",

		"URL Protocol",

		"/t",

		"REG_SZ",

		"/d",

		"",

		"/f",
	])?;

	RunReg::Fn(&[
		"add",

		&CommandKey,

		"/ve",

		"/t",

		"REG_SZ",

		"/d",

		&Command,

		"/f",
	])?;

	Ok(())
}

use super::RunReg;
