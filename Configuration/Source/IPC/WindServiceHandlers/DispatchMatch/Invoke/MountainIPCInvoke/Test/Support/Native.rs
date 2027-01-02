//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::Support::Native: every gated family on its Mountain baseline (nothing routes to Node)

/// Every gated family on its Mountain baseline (nothing routes to Node).
pub const Const: DomainFastPathTier = DomainFastPathTier {
	StorageToNode: false,

	SearchToNode: false,

	TerminalToNode: false,

	OutputToNode: false,

	DebugToNode: false,

	GitToNode: false,
};

use super::super::super::DomainFastPath::Tier::Struct as DomainFastPathTier;
