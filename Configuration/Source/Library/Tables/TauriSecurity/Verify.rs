//! # LibraryMountain::Tables::TauriSecurity::Verify: generated-vs-live Tauri security drift
//!
//! ## Contract
//!
//! - `Commands(Static_Commands, Live_ACL) -> Drift`: compares the generated
//!   `ALLOWED_COMMANDS` table with the application command wire names in the
//!   resolved Tauri ACL embedded in the binary for the active feature/profile.
//! - `Csp(Generated, Live) -> Vec<String>`: compares the generated `CSP`
//!   directive/value pairs with the CSP Tauri embedded from `tauri.conf.json`
//!   (including any build-time `--config` override).
//! - `Drift::{Is_Clean, Summary}`: bounded, human-readable report used by
//!   `Binary/Main/Entry/TauriSecurity::Fn` on `RunEvent::Ready`.
//!
//! ## Limits
//!
//! - Pure comparison of already-derived facts; no I/O and no Tauri calls. The
//!   caller supplies the live values.
//! - Drift is reported, never fatal: Tauri's ACL remains the enforcement layer.

/// Differences between the compiled generated Tauri security table and the
/// ACL/CSP state Tauri embedded for the active feature/profile build.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drift {
	/// Commands the generated static allowlist allows but Tauri's embedded ACL
	/// does not. Tauri rejects these before dispatch.
	pub Missing_From_ACL: Vec<String>,

	/// Application commands Tauri's embedded ACL allows but the generated
	/// static allowlist omits. The Mountain invoke gate rejects these.
	pub Extra_In_ACL: Vec<String>,

	/// Feature-gated handlers compiled into this build whose wire name is not
	/// in the generated static allowlist.
	pub Missing_Feature_Commands: Vec<String>,

	/// CSP directives whose generated value differs from, or is absent in, the
	/// embedded Tauri config (or embedded directives the table omits).
	pub Csp_Mismatches: Vec<String>,
}

impl Drift {
	/// Whether the generated table and the live security state agree.
	pub fn Is_Clean(&self) -> bool {
		self.Missing_From_ACL.is_empty()
			&& self.Extra_In_ACL.is_empty()
			&& self.Missing_Feature_Commands.is_empty()
			&& self.Csp_Mismatches.is_empty()
	}

	/// Bounded human-readable report (first 12 entries per category).
	pub fn Summary(&self) -> String {
		format!(
			"generated Tauri security table drifted from the embedded ACL/CSP: \
			 static-only commands [{}]; acl-only commands [{}]; missing active \
			 feature commands [{}]; csp [{}]",
			Bounded(&self.Missing_From_ACL),
			Bounded(&self.Extra_In_ACL),
			Bounded(&self.Missing_Feature_Commands),
			Bounded(&self.Csp_Mismatches)
		)
	}
}

/// First `LIMIT` entries joined with `, `, plus a count of the remainder.
fn Bounded(Items: &[String]) -> String {
	const LIMIT: usize = 12;

	if Items.is_empty() {
		return String::from("(none)");
	}

	let mut Text = String::new();

	for (Index, Each) in Items.iter().take(LIMIT).enumerate() {
		if Index > 0 {
			let _ = write!(Text, ", ");
		}

		let _ = write!(Text, "{Each}");
	}

	if Items.len() > LIMIT {
		let _ = write!(Text, " (+{} more)", Items.len() - LIMIT);
	}

	Text
}

/// Compare the generated static allowlist with the live embedded ACL's
/// application command wire names. Both sides are treated as sets; the live
/// list is expected in ascending order
/// (`RuntimeAuthority::app_command_allowlist`).
pub fn Commands(Static_Commands: &[&str], Live_ACL: &[String]) -> Drift {
	let Static: BBTreeSet<&str> = Static_Commands.iter().copied().collect();

	let Live: BBTreeSet<&str> = Live_ACL.iter().map(String::as_str).collect();

	Drift {
		Missing_From_ACL: Static
			.difference(&Live)
			.map(|Each| (*Each).to_string())
			.collect(),

		Extra_In_ACL: Live
			.difference(&Static)
			.map(|Each| (*Each).to_string())
			.collect(),

		Missing_Feature_Commands: Vec::new(),

		Csp_Mismatches: Vec::new(),
	}
}

/// Compare generated CSP directive/value pairs with the embedded Tauri
/// config's directive/value pairs. Reports mismatched values and directives
/// present on only one side.
pub fn Csp(
	Generated: &[(&str, &str)],

	Live: &[(String, String)],
) -> Vec<String> {
	let Live_Map: BBTreeMap<&str, &str> = Live
		.iter()
		.map(|(Name, Value)| (Name.as_str(), Value.as_str()))
		.collect();

	let Generated_Names: BBTreeSet<&str> =
		Generated.iter().map(|(Name, _)| *Name).collect();

	let mut Mismatches: Vec<String> = Vec::new();

	for (Name, Expected) in Generated {
		match Live_Map.get(Name) {
			Some(Actual) if Actual == Expected => {},

			Some(Actual) => {
				Mismatches.push(format!(
					"{Name}: generated [{Expected}] != embedded [{Actual}]"
				))
			},

			None => {
				Mismatches.push(format!(
					"{Name}: generated directive missing from embedded CSP"
				))
			},
		}
	}

	for Name in Live_Map.keys() {
		if !Generated_Names.contains(Name) {
			Mismatches.push(format!(
				"{Name}: embedded directive missing from generated CSP"
			));
		}
	}

	Mismatches
}

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
