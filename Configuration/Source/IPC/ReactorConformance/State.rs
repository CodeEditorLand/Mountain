//! # LibraryMountain::IPC::ReactorConformance::State: behavioural state-reactor conformance suites
//!
//! ## Contract
//!
//! - `Suites()` builds one behavioural `Suite` per migrated state reactor
//!   family in a fixed report order: `ConfigurationState`, `WorkspaceState`,
//!   `Documents`, `WorkingCopy`, `OutputChannels`, `Diagnostics`, `Markers`,
//!   `Keybindings`, `NavigationHistory`, `UIState`, `Tasks`, `Debug`,
//!   `Terminals`, `Decorations`, `ExtensionRegistry`, `ExtensionLock`,
//!   `LifecyclePhase`, `TestProviderState`, `TreeViews`, `Webviews`,
//!   `ScannedExtensions` and `ProviderRegistration`.
//! - Each suite exercises the real public reactor handle for its family in
//!   process and records `Passed` only when the documented observable semantics
//!   hold; each check runs in isolation and a panic becomes a structured
//!   `Failed` verdict with the panic message.
//! - A family whose reactor feature is not compiled emits exactly one
//!   `Unsupported` check and can never certify `Exact`.
//!
//! ## Limits
//!
//! - Under a reactor feature the default non-reactor implementation is compiled
//!   out, so state checks encode expected semantics rather than comparing
//!   default and reactor paths in the same process.
//! - Suites create fresh handles with unique keys and extension ids; no
//!   process-global state is shared between checks or suites.

pub mod Check;

mod ConfigurationState;

mod Debug;

mod Decorations;

mod Diagnostics;

mod Documents;

mod ExtensionLock;

mod ExtensionRegistry;

mod Keybindings;

mod LifecyclePhase;

mod Markers;

mod NavigationHistory;

mod OutputChannels;

mod ProviderRegistration;

mod ScannedExtensions;

mod Tasks;

mod Terminals;

mod TestProviderState;

mod TreeViews;

mod UIState;

mod Webviews;

mod WorkingCopy;

mod WorkspaceState;

use Reactor::Conformance::{Check as Conformance_Check, Suite};

/// Families covered by state-reactor suites, in report order.
pub fn Families() -> &'static [&'static str] {

	&[
		"ConfigurationState",

		"WorkspaceState",

		"Documents",

		"WorkingCopy",

		"OutputChannels",

		"Diagnostics",

		"Markers",

		"Keybindings",

		"NavigationHistory",

		"UIState",

		"Tasks",

		"Debug",

		"Terminals",

		"Decorations",

		"ExtensionRegistry",

		"ExtensionLock",

		"LifecyclePhase",

		"TestProviderState",

		"TreeViews",

		"Webviews",

		"ScannedExtensions",

		"ProviderRegistration",
	]
}

/// Builds every state-reactor behavioural suite in a fixed order.
pub fn Suites() -> Vec<Suite> {

	vec![
		ConfigurationState::Fn(),

		WorkspaceState::Fn(),

		Documents::Fn(),

		WorkingCopy::Fn(),

		OutputChannels::Fn(),

		Diagnostics::Fn(),

		Markers::Fn(),

		Keybindings::Fn(),

		NavigationHistory::Fn(),

		UIState::Fn(),

		Tasks::Fn(),

		Debug::Fn(),

		Terminals::Fn(),

		Decorations::Fn(),

		ExtensionRegistry::Fn(),

		ExtensionLock::Fn(),

		LifecyclePhase::Fn(),

		TestProviderState::Fn(),

		TreeViews::Fn(),

		Webviews::Fn(),

		ScannedExtensions::Fn(),

		ProviderRegistration::Fn(),
	]
}

/// Builds the single-`Unsupported` suite reported when `Feature` is not
/// compiled.
pub(super) fn Unsupported(Name:&str, Family:&str, Feature:&str) -> Suite {

	Suite::new(
		Name,

		Family,

		vec![Conformance_Check::Unsupported(
			format!("{Family}/feature-off"),

			format!("reactor:{Family}"),

			Family,

			format!(
				"{Feature} not compiled: no reactor implementation to exercise"
			),
		)],
	)
}
