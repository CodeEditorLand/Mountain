//! # LibraryMountain::IPC::ReactorParity::Source: provenance flags for catalog entries
//!
//! ## Contract
//!
//! - Each flag names one compiled fact table that contributed a surface to the
//!   parity catalog: `EffectClaim` (Rest effect claims), `RpcMethod`,
//!   `RpcDispatch`, `RpcHandler`, `RpcGap` (Water `Generated::RPC`) and
//!   `Descriptor` (`ReactorCommands` command descriptors).
//! - `union` combines provenance when several tables name the same surface;
//!   `contains` tests whether one table contributed.
//! - `Flags` lists every individual flag with its stable report label.
//! - With `ReactorSchema` compiled, catalog flags are translated from
//!   `ReactorSchema::Canonical::Provenance()`; the bit positions match
//!   `ReactorSchema::Provenance::Sources` one-for-one.
//!
//! ## Limits
//!
//! - Provenance records which tables named a surface, not how many rows did;
//!   duplicate rows (e.g. one Rest method claimed by two domains) share one
//!   bit.

/// Bit flags recording which generated fact tables contributed a surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Source(u16);

impl Source {

	/// Rest `effectClaims` row (`crate::EffectClaims::Rows`).
	pub const EffectClaim:Self = Self(1 << 0);

	/// Water generated RPC method row (`Generated::RPC::METHODS`).
	pub const RpcMethod:Self = Self(1 << 1);

	/// Water generated dispatch row (`Generated::RPC::DISPATCH`).
	pub const RpcDispatch:Self = Self(1 << 2);

	/// Water generated handler row (`Generated::RPC::HANDLERS`).
	pub const RpcHandler:Self = Self(1 << 3);

	/// Water generated gap row (`Generated::RPC::GAPS`).
	pub const RpcGap:Self = Self(1 << 4);

	/// `ReactorCommands` command descriptor (`Descriptor::All::Fn()`).
	pub const Descriptor:Self = Self(1 << 5);

	/// Every individual source flag with its stable report label.
	pub const Flags:[(&'static str, Self); 6] = [
		("EffectClaim", Self::EffectClaim),

		("RpcMethod", Self::RpcMethod),

		("RpcDispatch", Self::RpcDispatch),

		("RpcHandler", Self::RpcHandler),

		("RpcGap", Self::RpcGap),

		("Descriptor", Self::Descriptor),
	];

	/// Empty provenance.
	pub const fn None() -> Self { Self(0) }

	/// Every source flag combined.
	pub const fn All() -> Self {
		Self(
			Self::EffectClaim.0
				| Self::RpcMethod.0
				| Self::RpcDispatch.0
				| Self::RpcHandler.0
				| Self::RpcGap.0
				| Self::Descriptor.0,
		)
	}

	/// Whether every bit of `Other` is present in `self`.
	pub const fn contains(self, Other:Self) -> bool {
		self.0 & Other.0 == Other.0
	}

	/// Combine two provenances.
	pub const fn union(self, Other:Self) -> Self { Self(self.0 | Other.0) }

	/// Whether no source contributed.
	pub const fn is_empty(self) -> bool { self.0 == 0 }

	/// Raw bit representation.
	pub const fn bits(self) -> u16 { self.0 }
}
