//! # LibraryMountain::IPC::ReactorParity::Source: provenance flags for catalog entries
//!
//! ## Contract
//!
//! - Each flag names one compiled fact table that contributed an endpoint to
//!   the parity catalog: `EffectClaim` (Rest effect claims), `RPCMethod`,
//!   `RPCDispatch`, `RPCHandler`, `RPCGap` (generated `Generated::RPC`) and
//!   `Descriptor` (`ReactorCommands` command descriptors).
//! - `union` combines provenance when several tables name the same endpoint;
//!   `contains` tests whether one table contributed.
//! - `Flags` lists every individual flag with its stable report label.
//! - With `ReactorSchema` compiled, catalog flags are translated from
//!   `ReactorSchema::Canonical::Provenance()`; the bit positions match
//!   `ReactorSchema::Provenance::Sources` one-for-one.
//!
//! ## Limits
//!
//! - Provenance records which tables named an endpoint, not how many rows did;
//!   duplicate rows (e.g. one Rest method claimed by two domains) share one
//!   bit.

/// Bit flags recording which generated fact tables contributed an endpoint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Source(u16);

impl Source {
	/// Rest `effectClaims` row (`crate::EffectClaims::All()`).
	pub const EffectClaim: Self = Self(1 << 0);

	/// Maintain-generated RPC method row (`Generated::RPC::METHODS`).
	pub const RPCMethod: Self = Self(1 << 1);

	/// Maintain-generated dispatch row (`Generated::RPC::DISPATCH`).
	pub const RPCDispatch: Self = Self(1 << 2);

	/// Maintain-generated handler row (`Generated::RPC::HANDLERS`).
	pub const RPCHandler: Self = Self(1 << 3);

	/// Maintain-generated gap row (`Generated::RPC::GAPS`).
	pub const RPCGap: Self = Self(1 << 4);

	/// `ReactorCommands` command descriptor
	/// (`CommandDescriptor::All::File::Fn()`).
	pub const Descriptor: Self = Self(1 << 5);

	/// Every individual source flag with its stable report label.
	pub const Flags: [(&'static str, Self); 6] = [
		("EffectClaim", Self::EffectClaim),
		("RPCMethod", Self::RPCMethod),
		("RPCDispatch", Self::RPCDispatch),
		("RPCHandler", Self::RPCHandler),
		("RPCGap", Self::RPCGap),
		("Descriptor", Self::Descriptor),
	];

	/// Empty provenance.
	pub const fn None() -> Self { Self(0) }

	/// Every source flag combined.
	pub const fn All() -> Self {
		Self(
			Self::EffectClaim.0
				| Self::RPCMethod.0
				| Self::RPCDispatch.0
				| Self::RPCHandler.0
				| Self::RPCGap.0
				| Self::Descriptor.0,
		)
	}

	/// Whether every bit of `Other` is present in `self`.
	pub const fn contains(self, Other: Self) -> bool {
		self.0 & Other.0 == Other.0
	}

	/// Combine two provenances.
	pub const fn union(self, Other: Self) -> Self { Self(self.0 | Other.0) }

	/// Whether no source contributed.
	pub const fn is_empty(self) -> bool { self.0 == 0 }

	/// Raw bit representation.
	pub const fn bits(self) -> u16 { self.0 }
}
