//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFastPath::Tier: resolved domain fast-path tier flags
//!
//! ## Contract
//!
//! - `Struct`: the resolved `FamilyRoutesToNode` flags the domain fast path
//!   mirrors from the Echo dispatcher; `true` when the named family tier routes
//!   to Node and its Echo arm forwards the whole family to Cocoon.
//!
//! ## Limits
//!
//! - Flags only; the family classification and the admission rule live in
//!   `DomainFastPath::FamilyTierOf::Fn` and `DomainFastPath::Applies::Fn`.

/// Resolved `FamilyRoutesToNode` flags the domain fast path mirrors from the
/// Echo dispatcher: `true` when the named family's tier routes to Node and
/// its Echo arm forwards the whole family to Cocoon.
#[cfg(feature = "ReactorDomainCommands")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke)
struct Struct
{
	/// `TierStorage` routes to Node.
	pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) StorageToNode:
		bool,

	/// `TierSearch` routes to Node.
	pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) SearchToNode:
		bool,

	/// `TierTerminal` routes to Node.
	pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) TerminalToNode:
		bool,

	/// `TierOutputChannel` routes to Node.
	pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) OutputToNode:
		bool,

	/// `TierDebug` routes to Node.
	pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) DebugToNode:
		bool,

	/// `TierSCM` routes to Node.
	pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) GitToNode:
		bool,
}
