//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFastPath::Applies: descriptor-backed fast-path admission
//!
//! ## Contract
//!
//! - `Fn(Wire, Tier) -> bool`: `true` when the opt-in `ReactorDomainCommands`
//!   fast path may intercept `Wire` under the current tier routing `Tier`; only
//!   descriptor-backed wires in the owned families with a
//!   `CommandDescriptor::Find::Fn` row are eligible.
//!
//! ## Limits
//!
//! - Prefix and descriptor membership only; provider-relay wires (`auth:*`,
//!   `scm:createSourceControl`, `debug:*` relays, `decorations:get`) and the
//!   stock renderer `tasks:*`/`tasks.*` wires are excluded by family gate.

/// Whether the opt-in `ReactorDomainCommands` fast path may intercept `Wire`
/// under the current tier routing `Tier`.
///
/// Only descriptor-backed wires in the domain families this hook owns
/// (`configuration:`, `environment:`, `workbench:`, `search:`, `storage:`,
/// `workspaces:`, `terminal:`, `localPty:`, `output:`, `debug:`, `scm:`,
/// `commands:`, `process:`, `workingCopy:`, `themes:`, `window:`,
/// `keybinding:`, `decorations:`, `notification:`, `progress:` and
/// `git:`) are eligible; every other wire returns `false` and keeps the
/// existing Echo dispatcher. A wire in one of those families is still only
/// eligible when `CommandDescriptor::Find::Fn` has a row for it, so a prefix
/// without descriptor rows is never intercepted (`git:status` and
/// `progress:report` have no row). `tasks:*`/`tasks.*` are owned by the stock
/// TypeScript/Node Tasks service and are never admitted at any tier.
///
/// Within those families the helper mirrors the per-family tier gates of the
/// Echo dispatcher: `storage:*` is skipped when `TierStorage` routes to Node,
/// `search:*` when `TierSearch` does, `terminal:*`/`localPty:*` when
/// `TierTerminal` does, `output:*` when `TierOutputChannel` does,
/// `debug:*` when `TierDebug` does and `git:*` when `TierSCM` does. `TierSCM`
/// defaults to Mountain, so the ten `git:*` rows are admitted by
/// default and follow the SCM tier when it routes to Node. No
/// `TierConfiguration`, `TierEnvironment`, `TierWorkbench`, `TierWorkspace`,
/// `TierCommands`, `TierProcess`, `TierWorkingCopy`, `TierThemes`,
/// `TierWindow`, `TierKeybinding`, `TierDecorations`, `TierNotification` or
/// `TierProgress` gate exists in this dispatcher, so those families are not
/// tier-gated here either. `scm:*` has no tier gate for its native
/// reads/mutations (`TierSCM` gates `git:*`), and the unconditionally
/// forwarded `scm:createSourceControl` is never admitted. `decorations:get`
/// is likewise never admitted because its handler falls back to a Cocoon
/// provider on a cache miss and it has no descriptor row. `auth:*` is never
/// admitted because its Echo arm serves it through
/// `Authentication::ContractAuthentication`, which may await the registered
/// extension provider's reverse callback, and `debug:startDebugging`,
/// `debug:stopDebugging` and `debug:getSessions` are never admitted because
/// they relay to Cocoon on the Echo path (always for the first two; first, with
/// a native-provider fallback only when Cocoon returns no list, for the third).
#[cfg(feature = "ReactorDomainCommands")]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) fn Fn(
	Wire: &str,
	Tier: DomainFastPathTier,
) -> bool {
	let Some(Family) = DomainFamilyTierOf(Wire) else {
		return false;
	};

	if crate::IPC::CommandDescriptor::Find::Fn(Wire).is_none() {
		return false;
	}

	DomainFamilyStaysNative(Family, Tier)
}

use super::{
	FamilyStaysNative::Fn as DomainFamilyStaysNative,
	FamilyTierOf::Fn as DomainFamilyTierOf,
	Tier::Struct as DomainFastPathTier,
};
