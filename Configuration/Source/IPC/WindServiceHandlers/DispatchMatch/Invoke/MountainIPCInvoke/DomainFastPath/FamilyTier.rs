//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFastPath::FamilyTier: domain family tier gate
//!
//! ## Contract
//!
//! - `Enum`: the tier gate each domain family follows on the Echo dispatcher,
//!   or `Ungated` when the family has no `Tier*` prefix guard.
//!
//! ## Limits
//!
//! - Classification only; admission checks live in
//!   `DomainFastPath::Applies::Fn`.

/// The tier gate each domain family follows on the Echo dispatcher below.
/// `Ungated` families have no `Tier*` prefix guard there, so their native
/// arms are reached regardless of tier routing.
#[cfg(feature = "ReactorDomainCommands")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke)
enum Enum {
	/// No `Tier*` gate on the Echo path: `configuration:`, `environment:`,
	/// `workbench:`, `workspaces:`, `commands:`, `process:`, `workingCopy:`,
	/// `themes:`, `window:`, `keybinding:`, `decorations:`, `notification:`,
	/// `progress:` and the native `scm:*` reads/mutations.
	Ungated,

	/// Gated by `TierStorage` (`storage:*`).
	Storage,

	/// Gated by `TierSearch` (`search:*`).
	Search,

	/// Gated by `TierTerminal` (`terminal:*` and `localPty:*`).
	Terminal,

	/// Gated by `TierOutputChannel` (`output:*`).
	Output,

	/// Gated by `TierDebug` (`debug:*`).
	Debug,

	/// Owned by the stock TypeScript/Node Tasks service (`tasks:*`/`tasks.*`):
	/// classified so descriptor rows stay auditable, but never admitted to the
	/// native fast path at any tier.
	Tasks,

	/// Gated by `TierSCM` (`git:*`).
	Git,
}
