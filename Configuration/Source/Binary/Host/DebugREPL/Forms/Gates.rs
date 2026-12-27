//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Gates: compiled features and runtime flags
//!
//! ## Contract
//!
//! - `Names() -> Vec<&'static str>`: compiled Cargo features among the declared
//!   list, in declaration order; the single source for `state`'s `features=`
//!   field and the `gates.compiled` object. The list covers every Cargo feature
//!   declared in `Element/Mountain/Cargo.toml`, including every `Reactor*`
//!   gate: all 44 `Reactor*` leaves (among them `ReactorBuild`, which gates
//!   only build-script behavior and has no runtime dependency) and the
//!   `ReactorBackend` umbrella. The optional `Reactor` dependency is not a
//!   feature (`dep:Reactor` suppresses its implicit feature).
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
//! - A build with no `Reactor*` feature compiled still lists every `Reactor*`
//!   key in `gates.compiled` as `false` and omits them from `Names()` /
//!   `state`'s `features=`, so default behavior is unchanged.
//! - `Route` reports the requested preset, not the resolved route record; the
//!   resolved route is logged by `Prelude` at setup.

/// Declares the reported feature allow-list and its `Compiled` match from one
/// literal list, so a reported name can never drift from its
/// `cfg!(feature = "...")` check.
macro_rules! Reported {

	($($Name:literal),* $(,)?) => {
		/// Every Cargo feature this build reports on.
		pub(in crate::Binary::Host::DebugREPL) const Features:&[&str] =
			&[$($Name),*];

		/// Whether the named Cargo feature was compiled into this build.
		pub(in crate::Binary::Host::DebugREPL) fn Compiled(
			Name:&str,
		) -> bool {
			match Name {
				$($Name => cfg!(feature = $Name),)*

				_ => false,
			}
		}
	};
}

Reported!(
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
	// Reactor migration gates, in `Element/Mountain/Cargo.toml` declaration
	// order. `ReactorBackend` is the umbrella; `ReactorBuild` is the
	// build-script-only gate.
	"ReactorIPC",
	"ReactorTerminal",
	"ReactorConfiguration",
	"ReactorCommands",
	"ReactorRegistry",
	"ReactorWorkspaceState",
	"ReactorOutput",
	"ReactorExtensionLock",
	"ReactorDocuments",
	"ReactorUIState",
	"ReactorDiagnostics",
	"ReactorKeybindings",
	"ReactorDecorations",
	"ReactorRuntime",
	"ReactorSessions",
	"ReactorLanes",
	"ReactorSearch",
	"ReactorTerminalFanout",
	"ReactorTauriFanout",
	"ReactorTasks",
	"ReactorNavigation",
	"ReactorDebug",
	"ReactorTerminalState",
	"ReactorWindSync",
	"ReactorCapabilities",
	"ReactorCoverage",
	"ReactorBestEffort",
	"ReactorParity",
	"ReactorSchema",
	"ReactorConformance",
	"ReactorRpc",
	"ReactorProviders",
	"ReactorLifecycle",
	"ReactorTestProvider",
	"ReactorSurfaceState",
	"ReactorCodecs",
	"ReactorObservation",
	"ReactorExtensionState",
	"ReactorMainThread",
	"ReactorExtensionMetadata",
	"ReactorMementos",
	"ReactorDomainCommands",
	"ReactorSCMReplay",
	"ReactorNotificationProgress",
	"ReactorGitProcess",
	"ReactorBuild",
	"ReactorBackend",
);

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
