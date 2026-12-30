//! # LibraryMountain::Binary::Host::DeepLink::Register::RegisterLinux: XDG desktop-entry protocol registration
//!
//! ## Contract
//!
//! - `Fn(Schemes, Exe) -> Result<(), String>`: writes
//!   `$XDG_DATA_HOME/applications/land-url-handler.desktop` (default
//!   `~/.local/share/applications/`) declaring
//!   `MimeType=x-scheme-handler/<scheme>;` for every scheme, runs
//!   `update-desktop-database` best-effort and makes the entry the default
//!   handler for each scheme with `xdg-mime default`.
//! - `Desktop_Entry(Exe, Schemes) -> String`: pure `.desktop` file body; `Exec`
//!   is the double-quoted, escaped executable path followed by `%u`.
//! - `Exec_Quote(Value) -> String`: escapes `\`, `"`, `` ` ``, `$` and `%` per
//!   the freedesktop Desktop Entry `Exec` quoting rules.
//!
//! ## Limits
//!
//! - Per-user registration only; requires `xdg-mime` (xdg-utils) on `PATH`, and
//!   a non-zero exit or spawn failure is reported as `Err`.
//! - `update-desktop-database` is best-effort and its failure is ignored.
//! - Does not modify MIME databases or handlers for other users.

use std::path::{Path, PathBuf};

/// Quotes one `Exec` argument per the Desktop Entry specification.
fn Exec_Quote(Value:&str) -> String {
	let Escaped = Value
		.replace('\\', "\\\\")
		.replace('"', "\\\"")
		.replace('`', "\\`")
		.replace('$', "\\$")
		.replace('%', "%%");

	format!("\"{Escaped}\"")
}

/// Builds the `.desktop` file body for `Exe` and `Schemes`.
pub(super) fn Desktop_Entry(Exe:&Path, Schemes:&[String]) -> String {
	let MIME:Vec<String> = Schemes
		.iter()
		.map(|Scheme| format!("x-scheme-handler/{Scheme}"))
		.collect();

	format!(
		"[Desktop Entry]\nType=Application\nVersion=1.0\nName=Land\nComment=Land URL handler\nExec={} %u\nTerminal=false\nNoDisplay=true\nStartupNotify=false\nCategories=Utility;\nMimeType={};\n",
		Exec_Quote(&Exe.to_string_lossy()),
		MIME.join(";")
	)
}

/// Registers `Schemes` for `Exe` in the per-user XDG application database.
pub(super) fn Fn(Schemes:&[String], Exe:&Path) -> Result<(), String> {
	const File_Name:&str = "land-url-handler.desktop";

	let Data_Dir = Hosted::Environment::Read::OS("XDG_DATA_HOME")
		.map(PathBuf::from)
		.filter(|Path| !Path.as_os_str().is_empty())
		.or_else(|| {
			Hosted::Environment::Read::OS("HOME")
				.map(|Home| PathBuf::from(Home).join(".local").join("share"))
		})
		.ok_or_else(|| {
			String::from(
				"registerProtocol: neither XDG_DATA_HOME nor HOME is set",
			)
		})?;

	let Applications = Data_Dir.join("applications");

	std::fs::create_dir_all(&Applications).map_err(|Error| {
		format!(
			"registerProtocol: cannot create {}: {Error}",
			Applications.display()
		)
	})?;

	let File = Applications.join(File_Name);

	std::fs::write(&File, Desktop_Entry(Exe, Schemes)).map_err(|Error| {
		format!("registerProtocol: cannot write {}: {Error}", File.display())
	})?;

	let _ = Hosted::Process::Run::Block(
		&Hosted::Process::Specification::New("update-desktop-database")
			.With_Arguments([Applications.to_string_lossy().to_string()]),
		&Hosted::Process::Cancellation::New(),
	);

	let mut Failures:Vec<String> = Vec::new();

	for Scheme in Schemes {
		let MIME = format!("x-scheme-handler/{Scheme}");

		match Hosted::Process::Run::Block(
			&Hosted::Process::Specification::New("xdg-mime").With_Arguments([
				"default",
				File_Name,
				MIME.as_str(),
			]),
			&Hosted::Process::Cancellation::New(),
		) {
			Ok(Output) if Output.Success => {},

			Ok(Output) => {
				Failures.push(format!(
					"{Scheme}: xdg-mime exited {:?}",
					Output.ExitCode
				));
			},

			Err(Error) => {
				Failures.push(format!("{Scheme}: xdg-mime failed: {Error}"));
			},
		}
	}

	if Failures.is_empty() { Ok(()) } else { Err(Failures.join("; ")) }
}

#[cfg(test)]
mod Test {
	use std::path::Path;

	use super::{Desktop_Entry, Exec_Quote};

	#[test]
	fn Desktop_Entry_Lists_Every_Scheme() {
		let Schemes = vec![String::from("land"), String::from("fiddee")];

		let Entry = Desktop_Entry(Path::new("/opt/Land/Mountain"), &Schemes);

		assert!(Entry.contains("Exec=\"/opt/Land/Mountain\" %u\n"));

		assert!(Entry.contains(
			"MimeType=x-scheme-handler/land;x-scheme-handler/fiddee;\n"
		));

		assert!(Entry.contains("Type=Application\n"));

		assert!(Entry.contains("NoDisplay=true\n"));
	}

	#[test]
	fn Exec_Quote_Escapes_Special_Characters() {
		assert_eq!(Exec_Quote("/opt/My App/land"), "\"/opt/My App/land\"");

		assert_eq!(
			Exec_Quote("/opt/a\"b$c`d\\e%f"),
			"\"/opt/a\\\"b\\$c\\`d\\\\e%%f\""
		);
	}
}
