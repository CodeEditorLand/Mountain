//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Gates: compiled features and runtime flags
//!
//! ## Contract
//!
//! - `Names() -> Vec<&'static str>`: compiled Cargo features among the declared
//!   list, in declaration order; the single source for `state`'s `features=`
//!   field and the `gates.compiled` object.
//! - `Route() -> String`: the route preset named by `LandRoute` (trimmed,
//!   whitespace replaced by `_`), or `default` when unset/empty.
//! - `Fn() -> String`: answers `ok {"compiled":{...},"runtime":{...},
//!   "build":{...},"repl":{...}}`; `runtime` reports each allow-listed
//!   environment flag as its raw string or `null`.
//!
//! ## Limits
//!
//! - `runtime` reads only the fixed allow-list `EnvFlags`; unrelated
//!   environment variables (secrets, tokens) are never read or echoed.
//! - Compiled values come from `cfg!(feature = "...")`; the list must name only
//!   features declared in `Element/Mountain/Cargo.toml` (all do) so
//!   `unexpected_cfgs` stays quiet.
//! - `Route` reports the requested preset, not the resolved route record; the
//!   resolved route is logged by `Prelude` at setup.

/// Every Cargo feature this build reports on.
const Features:&[&str] = &[
	"DebugREPL",
	"ResearchPreview",
	"Debug",
	"DevLog",
	"Telemetry",
	"trace",
	"Test",
	"terminals",
	"ExtensionHostCocoon",
	"AirIntegration",
	"RouteServer",
	"RouteWindow",
	"RouteEmbedded",
	"RouteIPC",
	"RouteCocoon",
	"Water_Generated",
	"Water_Override",
	"MistDNS",
	"MistWebSocket",
	"cocoon",
	"grove",
];

/// Runtime environment flags reported by `gates` (fixed allow-list).
const EnvFlags:&[&str] = &[
	"DebugREPL",
	"DebugREPLPort",
	"CdpPort",
	"ResearchPreview",
	"Trace",
	"LandRoute",
	"LandProfile",
	"LandShell",
	"LandWorkbench",
	"DebugServer",
	"Inspect",
	"Disable",
	"TierShim",
	"LandTrustAllPermissions",
];

/// Whether the named Cargo feature was compiled into this build.
fn Compiled(Name:&str) -> bool {
	match Name {
		"DebugREPL" => cfg!(feature = "DebugREPL"),

		"ResearchPreview" => cfg!(feature = "ResearchPreview"),

		"Debug" => cfg!(feature = "Debug"),

		"DevLog" => cfg!(feature = "DevLog"),

		"Telemetry" => cfg!(feature = "Telemetry"),

		"trace" => cfg!(feature = "trace"),

		"Test" => cfg!(feature = "Test"),

		"terminals" => cfg!(feature = "terminals"),

		"ExtensionHostCocoon" => cfg!(feature = "ExtensionHostCocoon"),

		"AirIntegration" => cfg!(feature = "AirIntegration"),

		"RouteServer" => cfg!(feature = "RouteServer"),

		"RouteWindow" => cfg!(feature = "RouteWindow"),

		"RouteEmbedded" => cfg!(feature = "RouteEmbedded"),

		"RouteIPC" => cfg!(feature = "RouteIPC"),

		"RouteCocoon" => cfg!(feature = "RouteCocoon"),

		"Water_Generated" => cfg!(feature = "Water_Generated"),

		"Water_Override" => cfg!(feature = "Water_Override"),

		"MistDNS" => cfg!(feature = "MistDNS"),

		"MistWebSocket" => cfg!(feature = "MistWebSocket"),

		"cocoon" => cfg!(feature = "cocoon"),

		"grove" => cfg!(feature = "grove"),

		_ => false,
	}
}

/// The compiled Cargo features among the declared list.
pub fn Names() -> Vec<&'static str> {
	Features.iter().copied().filter(|Name| Compiled(Name)).collect()
}

/// The requested route preset (`LandRoute`), sanitised for the `state` line.
pub fn Route() -> String {
	let Raw = std::env::var("LandRoute").unwrap_or_default();

	let Trimmed = Raw.trim();

	if Trimmed.is_empty() {
		String::from("default")
	} else {
		Trimmed
			.chars()
			.map(|Each| {
				match Each.is_whitespace() {
					true => '_',
					false => Each,
				}
			})
			.collect()
	}
}

/// Answers the `gates` / `features` form.
pub fn Fn() -> String {
	let CompiledMap:serde_json::Map<String, Value> = Features
		.iter()
		.map(|Name| (Name.to_string(), Value::Bool(Compiled(Name))))
		.collect();

	let RuntimeMap:serde_json::Map<String, Value> = EnvFlags
		.iter()
		.map(|Name| {
			(
				Name.to_string(),
				match std::env::var(Name) {
					Ok(Value) => Value::String(Value),

					Err(_) => Value::Null,
				},
			)
		})
		.collect();

	Reply::Ok(json!({
		"build": {
			"debug_assertions": cfg!(debug_assertions),
			"pid": std::process::id(),
			"profile": if cfg!(debug_assertions) { "debug" } else { "release" },
			"target_arch": std::env::consts::ARCH,
			"target_os": std::env::consts::OS,
		},
		"compiled": CompiledMap,
		"repl": {
			"bound_port": super::super::super::Config::BoundPort::Get(),
			"enabled": super::super::super::Config::Enabled::Fn(),
			"port": super::super::super::Config::Port::Fn(),
		},
		"runtime": RuntimeMap,
	}))
}

use serde_json::{Value, json};

use super::super::Reply;
