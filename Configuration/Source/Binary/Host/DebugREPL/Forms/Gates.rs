//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Gates: compiled features and runtime flags
//!
//! ## Contract
//!
//! - `Features: &[&str]`: the generated `FeatureCore` report order
//!   (`Generated_FeatureCore::REPORT_ORDER`, written by `Maintain
//!   FeatureCore`), covering every Mountain Cargo feature exactly once in the
//!   legacy `state.features=` order (DebugREPL first, then the remaining gates,
//!   then the `Reactor*` family in declaration order, then appended core
//!   gates). There is no hand-maintained feature list in this form.
//! - `Compiled(Name) -> bool`: delegates to the generated
//!   `Generated_FeatureCore::Compiled` gate map (the same single generated
//!   source); a feature not in the map reports `false`.
//! - `Names() -> Vec<&'static str>`: compiled Cargo features among `Features`,
//!   in report order; the single source for `state`'s `features=` field and the
//!   `gates.compiled` object.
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
//! - Compiled values come from the generated `cfg!(feature = "...")` match;
//!   `REPORT_ORDER` names only features declared in
//!   `Element/Mountain/Cargo.toml` (validated by the FeatureCore registry) so
//!   `unexpected_cfgs` stays quiet.
//! - A build with no `Reactor*` feature compiled still lists every `Reactor*`
//!   key in `gates.compiled` as `false` and omits them from `Names()` /
//!   `state`'s `features=`, so default behavior is unchanged.
//! - `Route` reports the requested preset, not the resolved route record; the
//!   resolved route is logged by `Prelude` at setup.

/// Every Cargo feature this build reports on, in the generated report order
/// (`Maintain FeatureCore` → `Generated_FeatureCore::REPORT_ORDER`). The order
/// preserves the legacy `state.features=` wire order; no hand-maintained list.
pub(in crate::Binary::Host::DebugREPL) const Features:&[&str] =
	crate::Generated_FeatureCore::REPORT_ORDER;

/// Whether the named Cargo feature was compiled into this build, from the
/// generated `FeatureCore` gate map.
pub(in crate::Binary::Host::DebugREPL) fn Compiled(Name:&str) -> bool {

	crate::Generated_FeatureCore::Compiled(Name)
}

/// Runtime environment flags reported by `gates` (fixed allow-list).
const EnvFlags:&[&str] = &[
	"DebugREPL",

	"DebugREPLPort",

	"CdpPort",

	"ResearchPreview",

	"Trace",

	Common::Domain::Route::Environment::Route,

	Common::Domain::Route::Environment::Profile,

	Common::Domain::Route::Environment::Shell,

	Common::Domain::Route::Environment::Workbench,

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

	let Raw =
		Hosted::Environment::Read::String(Common::Domain::Route::Environment::Route).unwrap_or_default();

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

				match Hosted::Environment::Read::String(Name) {
					Some(Value) => Value::String(Value),

					None => Value::Null,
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
