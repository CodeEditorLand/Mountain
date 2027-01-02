//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::NativeValue: native policy read
//!
//! ## Contract
//!
//! - `Fn(Key, Kind) -> Option<Value>`: reads one watched definition from the
//!   OS-native policy store: macOS `defaults` (`com.github.copilot`, then
//!   `/Library/Managed Preferences/com.github.copilot.plist`), Windows
//!   `HKLM\SOFTWARE\Policies\GitHubCopilot` via `reg query`, or `None` on other
//!   platforms.
//!
//! ## Limits
//!
//! - Shells out to `defaults`/`reg`; a missing tool, failed command or
//!   unparseable output yields `None`.
//! - Windows `REG_DWORD` values are returned as numbers regardless of the
//!   declared kind; `REG_SZ` parsing honours `Kind::Enum`.

/// Read one watched definition from the OS-native policy store.
#[cfg(target_os = "macos")]
pub fn Fn(Key: &str, Kind: Kind::PolicyKindEnum) -> Option<Value> {
	for Domain in [MacOSBundle::Const, MacOSManagedPlist::Const] {
		let Ok(Output) = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("defaults")
				.With_Arguments(["read", Domain, Key]),
			&Hosted::Process::Cancellation::New(),
		) else {
			continue;
		};

		if !Output.Success {
			continue;
		}

		if let Some(Parsed) = ParseDefaults::Fn(&Output.Stdout.Text(), Kind) {
			return Some(Parsed);
		}
	}

	None
}

/// Read one watched definition from the Windows policy registry.
#[cfg(target_os = "windows")]
pub fn Fn(Key: &str, Kind: Kind::PolicyKindEnum) -> Option<Value> {
	let Output = Hosted::Process::Run::Block(
		&Hosted::Process::Specification::Specification::New("reg").With_Arguments([
			"query",
			WindowsRegistry::Const,
			"/v",
			Key,
		]),
		&Hosted::Process::Cancellation::New(),
	)
	.ok()?;

	if !Output.Success {
		return None;
	}

	let Text = Output.Stdout.Text();

	for Line in Text.lines() {
		let Line = Line.trim();

		if !Line.starts_with(Key) {
			continue;
		}

		let Parts: Vec<&str> = Line.split_whitespace().collect();

		let Some(Position) =
			Parts.iter().position(|Part| Part.starts_with("REG_"))
		else {
			continue;
		};

		let Data = Parts[Position + 1..].join(" ");

		match (Parts[Position], Kind) {
			("REG_DWORD", _) => {
				if let Ok(Number) = u64::from_str_radix(
					Data.trim().trim_start_matches("0x"),
					16,
				) {
					return Some(json!(Number));
				}
			},

			("REG_SZ", Kind::PolicyKindEnum::Boolean) => {
				if let Some(Flag) = Hosted::Text::Flag::Parse(Data.trim()) {
					return Some(json!(Flag));
				}
			},

			("REG_SZ", Kind::PolicyKindEnum::Number) => {
				if let Ok(Number) = Data.trim().parse::<i64>() {
					return Some(json!(Number));
				}
			},

			("REG_SZ", Kind::PolicyKindEnum::String) => {
				return Some(json!(Data.trim()));
			},

			_ => {},
		}
	}

	use serde_json::json;

	None
}

/// No native MDM policy store exists on other platforms.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn Fn(Key: &str, Kind: Kind::PolicyKindEnum) -> Option<Value> {
	let _ = (Key, Kind);

	None
}

use serde_json::Value;

use super::{
	super::Platform::{MacOSBundle, MacOSManagedPlist, WindowsRegistry},
	Kind,
};
#[cfg(target_os = "macos")]
use super::ParseDefaults;
