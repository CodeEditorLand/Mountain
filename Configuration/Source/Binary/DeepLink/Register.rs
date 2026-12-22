//! # LibraryMountain::Binary::DeepLink::Register: opt-in OS protocol registration
//!
//! ## Contract
//!
//! - `MaybeRegister()`: reads `RegisterProtocol` through
//!   `LandFixTier::Resolve` (`1`, `true`, `on`, `enabled`, `yes` enable it;
//!   anything else is a no-op). When enabled on Windows it writes
//!   `HKCU\Software\Classes\<scheme>` and
//!   `...\shell\open\command` for `land` and the resolved
//!   `ProductUrlProtocol` (`fiddee`) through `reg.exe add`, pointing the open
//!   command at the current executable with `"%1"`.
//! - `MUST` run only at runtime and only when explicitly enabled: no build
//!   step, no new crate and no registry write happens by default.
//! - On non-Windows platforms the function logs that registration is not
//!   implemented and returns; macOS `CFBundleURLTypes` and Linux `.desktop`
//!   MIME registration need bundler support and are reported, not attempted.
//!
//! ## Limits
//!
//! - Uses the `reg.exe` child process rather than the `winreg` crate: `winreg`
//!   is only a transitive lockfile entry, not a Mountain dependency, and adding
//!   it would change the lockfile.
//! - Writes per-user (`HKCU`) only; no elevation, no unregister helper and no
//!   verification read-back.
//! - Does not register `vscode://` (that would hijack an installed VS Code);
//!   only `land://` and the product protocol are registered.
//! - Registration is best-effort: a `reg.exe` failure is logged and startup
//!   continues.

use crate::dev_log;

/// Registers the OS URI schemes when `RegisterProtocol` is explicitly enabled.
pub fn MaybeRegister() {
	let Setting =
		crate::LandFixTier::Resolve("RegisterProtocol").unwrap_or_default();

	let Enabled = matches!(
		Setting.trim().to_ascii_lowercase().as_str(),
		"1" | "true" | "on" | "enabled" | "yes"
	);

	if !Enabled {
		return;
	}

	let Schemes = Schemes();

	#[cfg(target_os = "windows")]
	{
		let Exe = match std::env::current_exe() {
			Ok(Exe) => Exe,

			Err(Error) => {
				dev_log!(
					"lifecycle",
					"warn: [DeepLink] [RegisterProtocol] current_exe \
					 unavailable: {}",
					Error
				);

				return;
			},
		};

		for Scheme in &Schemes {
			match RegisterWindows(Scheme, &Exe) {
				Ok(()) => {
					dev_log!(
						"lifecycle",
						"[DeepLink] [RegisterProtocol] Registered {}:// -> {}",
						Scheme,
						Exe.display()
					);
				},

				Err(Error) => {
					dev_log!(
						"lifecycle",
						"warn: [DeepLink] [RegisterProtocol] Failed to register \
						 {}://: {}",
						Scheme,
						Error
					);
				},
			}
		}
	}

	#[cfg(not(target_os = "windows"))]
	{
		let _ = &Schemes;

		dev_log!(
			"lifecycle",
			"warn: [DeepLink] [RegisterProtocol] OS protocol registration is \
			 not implemented on this platform (schemes: {})",
			Schemes.join(", ")
		);
	}
}

/// Returns the schemes to register: `land` plus the product URL protocol.
fn Schemes() -> Vec<String> {
	let mut Schemes = vec!["land".to_string()];

	let Product = crate::LandFixTier::Resolve("ProductUrlProtocol")
		.unwrap_or_else(|| "fiddee".to_string());

	let Product = Product.trim().to_ascii_lowercase();

	if IsScheme(&Product) && !Schemes.contains(&Product) {
		Schemes.push(Product);
	}

	Schemes
}

/// Whether `Value` is a valid URI scheme name.
fn IsScheme(Value:&str) -> bool {
	let mut Chars = Value.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() => {},

		_ => return false,
	}

	Chars.all(|Each| {
		Each.is_ascii_alphanumeric() || matches!(Each, '+' | '-' | '.')
	})
}

/// Writes the per-user registry keys for one scheme.
#[cfg(target_os = "windows")]
fn RegisterWindows(Scheme:&str, Exe:&std::path::Path) -> Result<(), String> {
	let Root = format!("HKCU\\Software\\Classes\\{}", Scheme);

	let CommandKey = format!("{}\\shell\\open\\command", Root);

	let Command = format!("\"{}\" \"%1\"", Exe.display());

	RunReg(&[
		"add",
		&Root,
		"/ve",
		"/t",
		"REG_SZ",
		"/d",
		&format!("URL:{} Protocol", Scheme),
		"/f",
	])?;

	RunReg(&[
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

	RunReg(&[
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

/// Runs one `reg.exe add` invocation and maps a non-zero exit to an error.
#[cfg(target_os = "windows")]
fn RunReg(Args:&[&str]) -> Result<(), String> {
	let Output = std::process::Command::new("reg")
		.args(Args)
		.output()
		.map_err(|Error| format!("reg.exe spawn failed: {}", Error))?;

	if Output.status.success() {
		Ok(())
	} else {
		Err(format!(
			"reg.exe exited {:?}: {}",
			Output.status.code(),
			String::from_utf8_lossy(&Output.stderr).trim()
		))
	}
}
