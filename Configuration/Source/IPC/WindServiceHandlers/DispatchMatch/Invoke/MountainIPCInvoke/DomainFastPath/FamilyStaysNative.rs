//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFastPath::FamilyStaysNative: family tier gate decision
//!
//! ## Contract
//!
//! - `Fn(Family, Tier) -> bool`: `true` when the Echo dispatcher leaves
//!   `Family` native under `Tier` (the family tier does not route to Node, or
//!   the family has no gate).
//!
//! ## Limits
//!
//! - Reads only the resolved flags; it never resolves tier routing itself.

/// Whether the Echo dispatcher leaves `Family` native under `Tier`: `true`
/// when the family's tier does not route to Node (or the family has no gate).
#[cfg(feature = "ReactorDomainCommands")]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke) fn Fn(
	Family: DomainFamilyTier,

	Tier: DomainFastPathTier,
) -> bool {
	match Family {
		DomainFamilyTier::Ungated => true,

		DomainFamilyTier::Storage => !Tier.StorageToNode,

		DomainFamilyTier::Search => !Tier.SearchToNode,

		DomainFamilyTier::Terminal => !Tier.TerminalToNode,

		DomainFamilyTier::Output => !Tier.OutputToNode,

		DomainFamilyTier::Debug => !Tier.DebugToNode,

		DomainFamilyTier::Tasks => false,

		DomainFamilyTier::Git => !Tier.GitToNode,
	}
}

use super::{
	FamilyTier::Enum as DomainFamilyTier,
	Tier::Struct as DomainFastPathTier,
};
