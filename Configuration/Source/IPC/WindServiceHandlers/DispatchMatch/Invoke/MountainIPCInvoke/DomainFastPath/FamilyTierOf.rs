//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFastPath::FamilyTierOf: wire to domain family classification
//!
//! ## Contract
//!
//! - `Fn(Wire) -> Option<FamilyTier::Enum>`: classifies `Wire` into the domain
//!   family tier gate it follows, or `None` when the domain fast path does not
//!   own the wire at all.
//!
//! ## Limits
//!
//! - Prefix classification only; descriptor membership is checked by
//!   `DomainFastPath::Applies::Fn`.

/// Classify `Wire` into the domain family tier gate it follows, or `None`
/// when the domain fast path does not own the wire at all.
///
/// The prefix list matches the domain families of the Echo dispatcher below.
/// Provider-relay wires whose Echo arms await a provider callback or forward to
/// Cocoon are excluded even though the rest of their family is native:
/// `auth:*` (served natively through `Authentication::ContractAuthentication`,
/// but the trait reverse-calls the registered extension provider),
/// `debug:startDebugging` / `debug:stopDebugging`
/// (relay-only to Cocoon; the Grove dot wires run the native effect),
/// `debug:getSessions` (relays to Cocoon first and falls back to native
/// provider sessions only when Cocoon returns no list),
/// `scm:createSourceControl`, whose Echo arm forwards to Cocoon
/// unconditionally (a provider roundtrip), and `decorations:get`, whose
/// handler queries a Cocoon decoration provider on a cache miss and which
/// has no descriptor row. The high-frequency `progress:report` is not
/// excluded here, but it has no descriptor row, so the membership check in
/// `DomainFastPathApplies` keeps it on Echo.
#[cfg(feature = "ReactorDomainCommands")]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) fn Fn(
	Wire: &str,
) -> Option<DomainFamilyTier> {
	if Wire
		== Store::Foundation::Vocabulary::IPC::SCM::Create_Source_Control::Const
	{
		return None;
	}

	// `decorations:get` falls back to a Cocoon decoration provider on a cache
	// miss (and has no descriptor row), so it stays on the Echo path.
	if Wire == Store::Foundation::Vocabulary::IPC::Decorations::Get::Const {
		return None;
	}

	// `auth:*` is served natively through
	// `Authentication::ContractAuthentication`, which may await the registered
	// extension provider's reverse callback; it stays on the Echo path (no
	// descriptor row) at every tier.
	if Wire.starts_with("auth:") {
		return None;
	}

	// `debug:startDebugging` and `debug:stopDebugging` only relay to Cocoon
	// (the Grove dot wires run the native effect); `debug:getSessions` relays
	// to Cocoon first and falls back to native provider sessions only when
	// Cocoon returns no list. They have no descriptor row and stay on the Echo
	// path at every tier.
	if Wire == Store::Foundation::Vocabulary::IPC::Debug::Start_Debugging::Const
		|| Wire
			== Store::Foundation::Vocabulary::IPC::Debug::Stop_Debugging::Const
		|| Wire
			== Store::Foundation::Vocabulary::IPC::Debug::Get_Sessions::Const
	{
		return None;
	}

	// `tasks:*` / `tasks.*` are owned by the stock TypeScript/Node Tasks
	// service (FeatureCore TierGate::External): Mountain keeps no native Tasks
	// fallback, so the family is classified for descriptor auditing but never
	// admitted to the fast path and always forwards to Cocoon.
	if Wire.starts_with("tasks:") || Wire.starts_with("tasks.") {
		return Some(DomainFamilyTier::Tasks);
	}

	Some(
		if Wire.starts_with("configuration:")
			|| Wire.starts_with("environment:")
			|| Wire.starts_with("workbench:")
			|| Wire.starts_with("workspaces:")
			|| Wire.starts_with("commands:")
			|| Wire.starts_with("process:")
			|| Wire.starts_with("workingCopy:")
			|| Wire.starts_with("themes:")
			|| Wire.starts_with("window:")
			|| Wire.starts_with("keybinding:")
			|| Wire.starts_with("decorations:")
			|| Wire.starts_with("notification:")
			|| Wire.starts_with("progress:")
			|| Wire.starts_with("scm:")
		{
			DomainFamilyTier::Ungated
		} else if Wire.starts_with("storage:") {
			DomainFamilyTier::Storage
		} else if Wire.starts_with("search:") {
			DomainFamilyTier::Search
		} else if Wire.starts_with("terminal:") || Wire.starts_with("localPty:")
		{
			DomainFamilyTier::Terminal
		} else if Wire.starts_with("output:") {
			DomainFamilyTier::Output
		} else if Wire.starts_with("debug:") {
			DomainFamilyTier::Debug
		} else if Wire.starts_with("git:") {
			DomainFamilyTier::Git
		} else {
			return None;
		},
	)
}

use super::FamilyTier::Enum as DomainFamilyTier;
