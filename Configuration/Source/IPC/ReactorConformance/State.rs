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
//!   `ScannedExtensions`, `ProviderRegistration`, `MainThreadCore`,
//!   `EditorState`, `TestingState`, `ChatState`, `LanguageModelState`,
//!   `NotebookState`, `ServiceState`, `Mementos` and `ExtensionMetadata`.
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
//!   out (or remains only as an explicit opt-in alias), so state checks encode
//!   expected semantics rather than comparing default and reactor paths in the
//!   same process.
//! - The MainThread family suites are gated by `ReactorMainThread`, the memento
//!   suite by `ReactorMementos` and the extension-metadata suite by
//!   `ReactorExtensionMetadata`; each reports one `Unsupported` check when its
//!   feature is off.
//! - Suites create fresh handles with unique keys and extension ids; no
//!   process-global state is shared between checks or suites. The
//!   extension-metadata suite is the exception by contract: it exercises the
//!   process-global metadata handle under a process-wide guard with unique
//!   identifiers.

pub mod Check;

mod ChatState;

mod ConfigurationState;

mod Debug;

mod Decorations;

mod Diagnostics;

mod Documents;

mod EditorState;

mod ExtensionMetadata;

mod ExtensionLock;

mod ExtensionRegistry;

mod Keybindings;

mod LanguageModelState;

mod LifecyclePhase;

mod MainThreadCore;

#[cfg(feature = "ReactorMainThread")]
mod MainThreadSupport;

mod Markers;

mod Mementos;

mod NavigationHistory;

mod NotebookState;

mod OutputChannels;

mod ProviderRegistration;

mod ScannedExtensions;

mod ServiceState;

mod Tasks;

mod Terminals;

mod TestProviderState;

mod TestingState;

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

		"MainThreadCore",

		"EditorState",

		"TestingState",

		"ChatState",

		"LanguageModelState",

		"NotebookState",

		"ServiceState",

		"Mementos",

		"ExtensionMetadata",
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

		MainThreadCore::Fn(),

		EditorState::Fn(),

		TestingState::Fn(),

		ChatState::Fn(),

		LanguageModelState::Fn(),

		NotebookState::Fn(),

		ServiceState::Fn(),

		Mementos::Fn(),

		ExtensionMetadata::Fn(),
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
