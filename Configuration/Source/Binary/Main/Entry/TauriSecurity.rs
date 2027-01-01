//! # LibraryMountain::Binary::Main::Entry::TauriSecurity: post-ready drift check for the compiled Tauri security table
//!
//! ## Contract
//!
//! - `Fn(&AppHandle<Wry>) -> Result<(), String>`: compares the compiled
//!   generated table (`Tables::TauriSecurity`) with the security state Tauri
//!   actually embedded for the active feature/profile build:
//!   - application command wire names in the resolved runtime ACL
//!     (`AppHandle::acl_app_commands`, a plain reference read when Tauri's
//!     `dynamic-acl` feature is off);
//!   - `app.security.csp` from the embedded `tauri.conf.json` (including any
//!     build-time `--config` override);
//!   - the feature-gated handlers this binary compiled in (`DebugREPL`,
//!     `MistDNS`) must appear in the generated static allowlist.
//!   Returns `Err(summary)` on drift and `Ok(())` when clean. Never panics and
//!   never blocks startup: `Binary::Main::Entry::Run::Fn` runs it once on
//!   `RunEvent::Ready` and logs the error as a warning, and
//!   `Binary::Initialize::StateBuild::ValidateCapabilities::Fn` also calls it
//!   for its state-build probe.
//!
//! ## Limits
//!
//! - Verification only: Tauri's ACL remains the enforcement layer and the
//!   Mountain invoke gate (`Binary/Main/Entry/TauriInvokeGate::Fn`) is the
//!   additive static check. Deferred until `RunEvent::Ready`, so CLI-only exits
//!   that never reach the event loop skip it.
//! - The feature-gated wire list below mirrors the `#[cfg(feature = ...)]`
//!   attributes in `Window/Build.rs`; extend it when a new gated handler is
//!   registered.
//! - Compares `app.security.csp` only; a dev-only `devCsp` override is not part
//!   of the generated table and is not compared.

/// Compare the generated Tauri security table with the ACL/CSP embedded in
/// this binary and the feature-gated handlers this build compiled in.
pub fn Fn(Handle:&tauri::AppHandle<tauri::Wry>) -> Result<(), String> {

	use crate::Tables::TauriSecurity;

	let Live_ACL = Handle.acl_app_commands();

	let Static_Commands = TauriSecurity::Active_Allowed_Commands();

	let Static_Csp = TauriSecurity::Active_Csp();

	let mut Drift = TauriSecurity::Verify::Commands(Static_Commands, &Live_ACL);

	Drift.Missing_Feature_Commands = Active_Gated_Commands()
		.into_iter()
		.filter(|Wire| !TauriSecurity::Is_Allowed_Command(*Wire))
		.map(|Wire| Wire.to_string())
		.collect();

	Drift.Csp_Mismatches = TauriSecurity::Verify::Csp(
		Static_Csp,

		&(match Handle.config().app.security.csp.as_ref() {
			Some(Csp) => Csp_Pairs(Csp),

			None => Vec::new(),
		}),
	);

	if Drift.Is_Clean() {
		dev_log!(
			"lifecycle",

			"[TauriSecurity] verified: capability={} {} static commands == \
			 embedded ACL, {} CSP directives == embedded config",
			TauriSecurity::Active_Capability_Identifier(),

			Static_Commands.len(),

			Static_Csp.len()
		);

		return Ok(());
	}

	Err(Drift.Summary())
}

/// Wire names of handlers that `Window/Build.rs` gates inside
/// `generate_handler!` and that this build actually compiled in.
fn Active_Gated_Commands() -> Vec<&'static str> {

	let mut Commands:Vec<&'static str> = Vec::new();

	if crate::Generated_FeatureCore::Runtime::Feature::DebugREPL {
		Commands.push("DebugREPLResult");
	}

	if crate::Generated_FeatureCore::Runtime::Feature::MistDNS {
		Commands.extend_from_slice(&[
			"dns_get_forward_allowlist",

			"dns_get_health_status",

			"dns_get_server_info",

			"dns_get_zone_info",

			"dns_health_check",

			"dns_resolve",

			"dns_test_resolution",
		]);
	}

	Commands
}

/// Normalise Tauri's embedded CSP config to sorted directive/value pairs with
/// the same value spelling `Tools::TauriSurface` used for the generated table
/// (inline strings verbatim, lists joined by a single space).
fn Csp_Pairs(Csp:&tauri::utils::config::Csp) -> Vec<(String, String)> {

	use tauri::utils::config::{Csp as Csp_Enum, CspDirectiveSources};

	let mut Pairs:Vec<(String, String)> = match Csp {
		Csp_Enum::Policy(Policy) => {
			Policy
				.split(';')
				.filter_map(|Directive| {
					let Trimmed = Directive.trim();

					let mut Tokens = Trimmed.split_whitespace();

					let Name = Tokens.next()?.to_string();

					Some((Name, Tokens.collect::<Vec<_>>().join(" ")))
				})
				.collect()
		},

		Csp_Enum::DirectiveMap(Map) => {
			Map.iter()
				.map(|(Name, Sources)| {
					(
						Name.clone(),

						match Sources {
							CspDirectiveSources::Inline(Text) => Text.clone(),

							CspDirectiveSources::List(Items) => Items.join(" "),
						},
					)
				})
				.collect()
		},
	};

	Pairs.sort();

	Pairs
}

use crate::dev_log;
