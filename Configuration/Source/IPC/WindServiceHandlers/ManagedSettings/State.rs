//! # LibraryMountain::IPC::WindServiceHandlers::ManagedSettings::State: native managed-settings state and policy reads
//!
//! ## Contract
//!
//! - `Definitions() -> &'static Mutex<HashMap<String, Kind>>`: returns the
//!   watched definition table, seeded with `Controls()`.
//! - `Controls() -> &'static [(&'static str, Kind)]`: returns the
//!   transport/control definitions that are always watched.
//! - `Managed() -> Value`: reads every watched definition from the OS-native
//!   policy store and returns the present values as a JSON object.
//! - `NativeValue(<Key>, <Kind>) -> Option<Value>`: reads one definition from
//!   macOS `defaults` (`com.github.copilot`, then `/Library/Managed
//!   Preferences/com.github.copilot.plist`), Windows
//!   `HKLM\SOFTWARE\Policies\GitHubCopilot` via `reg query`, or returns `None`
//!   on other platforms.
//! - `MUST` only read keys in `Definitions()` when building the bag (mechanism:
//!   `Managed` iterates the watched snapshot).
//! - Refuses a value whose text does not parse as the declared kind by omitting
//!   it from the bag (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `NativeValue` shells out to `defaults`/`reg`; a missing tool, failed
//!   command or unparseable output yields `None`.
//! - The table is process-wide and shared; `updatePolicyDefinitions` owns
//!   pruning keys that are no longer watched.
//! - Windows `REG_DWORD` values are returned as numbers regardless of the
//!   declared kind; `REG_SZ` parsing honours `Kind`.

use std::{collections::HashMap, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value};

/// macOS CFPreferences application id for GitHub Copilot managed preferences.
const MacOSBundle:&str = "com.github.copilot";

/// macOS managed-preferences file path, read when the user domain has no key.
const MacOSManagedPlist:&str =
	"/Library/Managed Preferences/com.github.copilot.plist";

/// Windows registry root for GitHub Copilot policies.
const WindowsRegistry:&str = "HKLM\\SOFTWARE\\Policies\\GitHubCopilot";

/// The type a watched policy definition expects, mirroring the upstream
/// `{ type: 'string' | 'number' | 'boolean' }` declaration.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {

	/// A string-valued policy setting.
	String,

	/// A numeric policy setting.
	Number,

	/// A boolean policy setting.
	Boolean,
}

/// Process-wide watched definition table, initialized on first access.
static Watched:OnceLock<Mutex<HashMap<String, Kind>>> = OnceLock::new();

/// The watched definition table, seeded with the upstream control definitions.
pub fn Definitions() -> &'static Mutex<HashMap<String, Kind>> {

	Watched.get_or_init(|| {
		let mut Table = HashMap::new();

		for (Key, Kind) in Controls() {
			Table.insert((*Key).to_string(), *Kind);
		}

		Mutex::new(Table)
	})
}

/// The transport/control definitions always watched, mirroring
/// `MANAGED_SETTINGS_CONTROL_DEFINITIONS`.
pub fn Controls() -> &'static [(&'static str, Kind)] {

	&[
		("permissions.ask", Kind::String),

		("permissions.allow", Kind::String),

		("permissions.deny", Kind::String),

		("permissions.defaultMode", Kind::String),

		("permissions.disableAssistedPermissionsMode", Kind::Boolean),

		("permissions.disableBypassPermissionsMode", Kind::String),

		("permissions.limitTo", Kind::String),

		("permissions.model", Kind::String),

		("forceRemoteSettingsRefresh", Kind::Boolean),

		("strictKnownMarketplaces", Kind::String),

		("vscode.temporaryAllowLocalHarness", Kind::Boolean),

		("vscode.allowedHarnesses", Kind::String),

		("sandbox.enabled", Kind::Boolean),

		("sandbox.sandboxMcpServers", Kind::Boolean),

		("sandbox.sandboxLspServers", Kind::Boolean),

		("sandbox.auth.git", Kind::Boolean),

		("sandbox.auth.gh", Kind::Boolean),

		("sandbox.allowBypass", Kind::Boolean),

		("sandbox.userPolicy.network.allowOutbound", Kind::Boolean),

		("sandbox.userPolicy.network.allowLocalNetwork", Kind::Boolean),

		("sandbox.userPolicy.network.allowedHosts", Kind::String),

		("sandbox.userPolicy.filesystem.readwritePaths", Kind::String),

		("sandbox.userPolicy.filesystem.readonlyPaths", Kind::String),

		("sandbox.userPolicy.filesystem.deniedPaths", Kind::String),

		("sandbox.allowDevToolAccess", Kind::Boolean),

		("autoTier", Kind::String),

		("fusionTier", Kind::String),

		("communication.support.url", Kind::String),

		("telemetry.capture.prompts", Kind::Boolean),

		("telemetry.capture.responses", Kind::Boolean),

		("telemetry.capture.toolArguments", Kind::Boolean),

		("telemetry.capture.toolOutput", Kind::Boolean),

		("telemetry.capture.policyDetail", Kind::Boolean),
	]
}

/// Read every watched definition's value from the OS-native policy store.
pub fn Managed() -> Value {

	let Snapshot:Vec<(String, Kind)> = Definitions()
		.lock()
		.iter()
		.map(|(Key, Kind)| (Key.clone(), *Kind))
		.collect();

	let mut Out = Map::new();

	for (Key, Kind) in Snapshot {
		if let Some(Value) = NativeValue(&Key, Kind) {
			Out.insert(Key, Value);
		}
	}

	Value::Object(Out)
}

/// Read one watched definition from the OS-native policy store.
#[cfg(target_os = "macos")]
pub fn NativeValue(Key:&str, Kind:Kind) -> Option<Value> {

	for Domain in [MacOSBundle, MacOSManagedPlist] {
		let Ok(Output) = std::process::Command::new("defaults")
			.args(["read", Domain, Key])
			.output()

		else {
			continue;
		};

		if !Output.status.success() {
			continue;
		}

		if let Some(Parsed) =
			ParseDefaults(&String::from_utf8_lossy(&Output.stdout), Kind)

		{
			return Some(Parsed);
		}
	}

	None
}

/// Parse one `defaults read` value as the declared kind.
#[cfg(target_os = "macos")]
fn ParseDefaults(Text:&str, Kind:Kind) -> Option<Value> {

	use serde_json::json;

	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return None;
	}

	match Kind {
		Kind::Boolean => {
			match Trimmed.trim_matches('"') {
				"1" | "true" | "TRUE" | "YES" | "yes" => {
					Some(Value::Bool(true))
				},

				"0" | "false" | "FALSE" | "NO" | "no" => {
					Some(Value::Bool(false))
				},

				_ => None,
			}
		},

		Kind::Number => {
			match Trimmed.parse::<i64>() {
				Ok(Number) => Some(json!(Number)),

				Err(_) => {
					match Trimmed.parse::<f64>() {
						Ok(Number) => Some(json!(Number)),

						Err(_) => None,
					}
				},
			}
		},

		Kind::String => {
			Some(Value::String(Trimmed.trim_matches('"').to_string()))
		},
	}
}

/// Read one watched definition from the Windows policy registry.
#[cfg(target_os = "windows")]
pub fn NativeValue(Key:&str, Kind:Kind) -> Option<Value> {

	use serde_json::json;

	let Output = std::process::Command::new("reg")
		.args(["query", WindowsRegistry, "/v", Key])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	let Text = String::from_utf8_lossy(&Output.stdout);

	for Line in Text.lines() {
		let Line = Line.trim();

		if !Line.starts_with(Key) {
			continue;
		}

		let Parts:Vec<&str> = Line.split_whitespace().collect();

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

			("REG_SZ", Kind::Boolean) => {
				match Data.trim() {
					"1" | "true" | "TRUE" => return Some(json!(true)),

					"0" | "false" | "FALSE" => return Some(json!(false)),

					_ => {},
				}
			},

			("REG_SZ", Kind::Number) => {
				if let Ok(Number) = Data.trim().parse::<i64>() {
					return Some(json!(Number));
				}
			},

			("REG_SZ", Kind::String) => {
				return Some(json!(Data.trim()));
			},

			_ => {},
		}
	}

	None
}

/// No native MDM policy store exists on other platforms.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn NativeValue(Key:&str, Kind:Kind) -> Option<Value> {

	let _ = (Key, Kind);

	None
}
