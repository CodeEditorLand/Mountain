//! # CLI::Capability: declared CLI capabilities and the typed refusals they own
//!
//! ## Contract
//!
//! - `Capability`: the closed set of Mountain CLI features that are declared
//!   but not owned by this build. It is the single list `CLI::Run::Fn` reads
//!   instead of writing inline refusal text in its dispatch arms.
//! - `Definitions`: one row per `Capability` with the two stable facts every
//!   refusal repeats: the upstream VS Code flag spelling it corresponds to and
//!   the portable reason the capability is refused. A new refusal is one new
//!   variant and one new row.
//! - `Open`: the `Open`-verb refusals (`NewWindow`, `Remote`, `Status`,
//!   `Profile`). `Open` returns the disabled row when the verb matched a
//!   disabled capability, in the declared order.
//! - `Refusal`: the human-readable sentence built from the row (`--Flag` is not
//!   supported: `Reason`; `Owner`). `CLI::Run::Fn` returns this string, so the
//!   reason is data, not a hand-typed message.
//! - `Unsupported`: `Result` failure kind for the one forwarded limitation
//!   (`--Wait` per-file close tracking for forwarded launches), so a caller can
//!   name the limitation instead of matching text.
//! - `MUST` keep every disabled row describing a capability the CLI has no
//!   shared owner for; when an owner exists, the capability moves into
//!   `CLI::Run::Fn` and its row is deleted (mechanism: one closed list).
//!
//! ## Limits
//!
//! - Does not execute or parse anything; `CLI::Run::Fn` owns dispatch and
//!   `CLI::Verb` owns the flag spellings.
//! - The rows are this owner's declared CLI policy. They carry no generated
//!   FeatureCore capability value: the CLI is a host boundary that stock VS
//!   Code Workbench never reaches, and no generated capability row names it
//!   yet. The generated cross-variant coverage matrix takes these rows as
//!   `Disabled` cells when a Maintain generator emits them (see the CLI
//!   follow-up note in task-48).
//!
//! Because: one typed list of declared-but-unsupported CLI capabilities means
//! every refusal is distinguishable, testable and editable in one place.

/// One declared CLI capability this build does not own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
	/// `--NewWindow` / `--ReuseWindow`: one main window per instance; start
	/// another instance with its own `--user-data-dir` instead.
	NewWindow,

	/// `--Remote`: the desktop CLI does not open a remote window; remote
	/// workbenches run through the Remote route with the remote authority from
	/// `VSCODE_REMOTE_NAME`.
	Remote,

	/// `--Status`: process usage and diagnostics are served by the running
	/// app's IPC status commands; no standalone status owner exists yet.
	Status,

	/// `--Profile`: user-data profiles are not modelled; use
	/// `--user-data-dir` for an isolated profile root.
	Profile,

	/// `Tunnel`: tunnel forwarding is withheld in this build (no code-tunnel
	/// CLI or GitHub session backend).
	Tunnel,
}

/// The stable facts of one disabled capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Definition {
	/// The capability this row describes.
	pub Capability: Capability,

	/// Upstream VS Code flag spelling the capability corresponds to.
	pub Flag: &'static str,

	/// Portable reason the capability is refused in this build.
	pub Reason: &'static str,

	/// The existing owner or alternative the caller should use instead.
	pub Owner: &'static str,
}

/// Every disabled capability row, in declaration order.
pub const Definitions: &[Definition] = &[
	Definition {
		Capability: Capability::NewWindow,

		Flag: "--NewWindow",

		Reason: "this host opens one main window per instance",

		Owner: "start another instance with its own --user-data-dir",
	},
	Definition {
		Capability: Capability::Remote,

		Flag: "--Remote",

		Reason: "the desktop CLI does not open a remote window",

		Owner: "remote workbenches run through the Remote route (LandRemoteURL) with the remote authority from VSCODE_REMOTE_NAME, and tunnel forwarding is withheld",
	},
	Definition {
		Capability: Capability::Status,

		Flag: "--Status",

		Reason: "process usage and diagnostics are served by the running app's IPC status commands",

		Owner: "no standalone status owner exists yet",
	},
	Definition {
		Capability: Capability::Profile,

		Flag: "--Profile",

		Reason: "user-data profiles are not modelled",

		Owner: "use --user-data-dir for an isolated profile root",
	},
	Definition {
		Capability: Capability::Tunnel,

		Flag: "Tunnel",

		Reason: "tunnel forwarding is withheld in this build",

		Owner: "no code-tunnel CLI or GitHub session backend exists",
	},
];

/// Returns the row for one disabled capability.
pub fn Definition_Of(Capability: Capability) -> &'static Definition {
	&Definitions
		.iter()
		.find(|Row| Row.Capability == Capability)
		.expect("every Capability has a Definition row")
}

/// Builds the refusal message one disabled capability produces.
pub fn Refusal(Capability: Capability) -> String {
	let Row = Definition_Of(Capability);

	format!("{} is not supported: {}; {}", Row.Flag, Row.Reason, Row.Owner)
}

/// The dispatched outcome of one `Open` verb when it matched a disabled
/// capability, or `None` when the verb is supported.
pub fn Open(
	NewWindow: bool,

	Remote: Option<&str>,

	Status: bool,

	Profile: Option<&str>,
) -> Option<String> {
	if NewWindow {
		return Some(Refusal(Capability::NewWindow));
	}

	if Remote.is_some() {
		return Some(Refusal(Capability::Remote));
	}

	if Status {
		return Some(Refusal(Capability::Status));
	}

	if Profile.is_some() {
		return Some(Refusal(Capability::Profile));
	}

	None
}

/// The forwarded `--Wait` limitation: a launch that lands in an existing
/// primary cannot wait for the files it opened to close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsupported {
	/// The flag whose forwarded form is not implemented.
	pub Flag: &'static str,

	/// The exact limitation the caller should read.
	pub Reason: &'static str,
}

/// The forwarded `--Wait` close-tracking variation, or `None` for any other
/// combination.
pub fn Wait_Forwarded(Wait: bool, Forwarded: bool) -> Option<Unsupported> {
	if Wait && Forwarded {
		return Some(Unsupported {
			Flag: "--Wait",

			Reason: "per-file close waiting for a launch forwarded to the running instance is not tracked; the waiting process exits with the primary window",
		});
	}

	None
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn every_capability_has_one_definition_row() {
		for Each in [
			Capability::NewWindow,
			Capability::Remote,
			Capability::Status,
			Capability::Profile,
			Capability::Tunnel,
		] {
			let Count =
				Definitions.iter().filter(|Row| Row.Capability == Each).count();

			assert_eq!(Count, 1, "{Each:?} needs exactly one definition row");
		}
	}

	#[test]
	fn refusal_names_flag_reason_and_owner() {
		let Text = Refusal(Capability::Profile);

		assert!(Text.contains("--Profile"));

		assert!(Text.contains("--user-data-dir"));
	}

	#[test]
	fn open_refuses_in_declared_order_and_accepts_a_plain_open() {
		assert_eq!(Open(false, None, false, None), None);

		assert!(
			Open(true, Some("authority"), false, None)
				.unwrap()
				.contains("--NewWindow")
		);

		assert!(
			Open(false, Some("authority"), false, None)
				.unwrap()
				.contains("--Remote")
		);
	}

	#[test]
	fn forwarded_wait_has_one_typed_unsupported_row() {
		assert_eq!(Wait_Forwarded(true, false), None);

		assert_eq!(Wait_Forwarded(false, true), None);

		let Row = Wait_Forwarded(true, true).unwrap();

		assert_eq!(Row.Flag, "--Wait");

		assert!(Row.Reason.contains("forwarded"));
	}
}
