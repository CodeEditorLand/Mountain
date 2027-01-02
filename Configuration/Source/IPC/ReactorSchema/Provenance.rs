//! # LibraryMountain::IPC::ReactorSchema::Provenance: routing fact provenance of canonical ids
//!
//! ## Contract
//!
//! - Every row registered by a routing fact source (`EffectClaim`, generated
//!   `RPC` tables and `ReactorCommands` descriptors) records one `Sources` flag
//!   for its id, even when an earlier schema source already owns the canonical
//!   descriptor for that id.
//! - `owner` is the first non-empty owner in registration order, which is the
//!   routing precedence order `EffectClaim`, `METHODS`, `DISPATCH`, `HANDLERS`,
//!   `GAPS`, `Descriptor`.
//! - `side` is the first RPC row side registered for the id; `capability` and
//!   `contract` are the descriptor contribution's declared values when a
//!   command descriptor contributed.
//! - `Canonical::Provenance()` returns the map compiled in the same pass as
//!   `Canonical::Current()`; every key resolves in `Current()`.
//!
//! ## Limits
//!
//! - Provenance records table membership, not row counts: duplicate rows share
//!   one flag.
//! - `VSCodeAPI` rows (`vscode-api.json`, `vscode.d.ts`) are canonical
//!   descriptors but not routing-catalog sources, so they record no entry here.
//! - Reverse transport rows (`Reverse/<Key>/<Request|Notification>`) are
//!   canonical descriptors but not routing-catalog sources, so they record no
//!   entry here and `ReactorParity::Catalog` counts stay unchanged.
//! - Domain command descriptor rows (`CommandDescriptor::Domain`) describe
//!   native Wind handlers already reachable through the default dispatcher, not
//!   inbound generated surfaces, so they record no entry here and
//!   `ReactorParity::Catalog` counts stay unchanged.
//! - The map is declared metadata compiled from the generated tables, not
//!   behavioural proof.

use Reactor::Capability::Capability::Capability;
use Reactor::Routing::Contract::Contract;

/// Bit flags recording which routing fact tables named one canonical id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Sources(u8);

impl Sources {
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
	pub const fn bits(self) -> u8 { self.0 }
}

/// Accumulated provenance of one canonical id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
	/// First non-empty owner in registration (routing precedence) order.
	pub owner: String,

	/// Routing fact tables that named this id.
	pub sources: Sources,

	/// First RPC row side registered for the id, when an RPC table named it.
	pub side: Option<&'static str>,

	/// Capability declared by a contributing command descriptor, when any.
	pub capability: Option<Capability>,

	/// Contract declared by a contributing command descriptor, when any.
	pub contract: Option<Contract>,
}

/// Routing fact provenance keyed by canonical descriptor id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provenance {
	/// Records sorted by id.
	entries: BBTreeMap<String, Record>,
}

impl Provenance {
	/// Create an empty provenance map.
	pub fn new() -> Self { Self::default() }

	/// Record one fact-table contribution for `ID`; repeated contributions
	/// union flags and keep the first non-empty owner, side, capability and
	/// contract.
	pub fn record(
		&mut self,

		ID: &str,

		Source: Sources,

		Owner: &str,

		Side: Option<&'static str>,

		Capability: Option<Capability>,

		Contract: Option<Contract>,
	) {
		let Record = self.entries.entry(ID.to_string()).or_insert_with(|| {
			Record {
				owner: String::new(),

				sources: Sources::None(),

				side: None,

				capability: None,

				contract: None,
			}
		});

		Record.sources = Record.sources.union(Source);

		if Record.owner.is_empty() && !Owner.is_empty() {
			Record.owner = Owner.to_string();
		}

		if Record.side.is_none() {
			Record.side = Side;
		}

		if Record.capability.is_none() {
			Record.capability = Capability;
		}

		if Record.contract.is_none() {
			Record.contract = Contract;
		}
	}

	/// Look up the provenance record of one canonical id.
	pub fn get(&self, ID: &str) -> Option<&Record> { self.entries.get(ID) }

	/// Every `(id, record)` pair sorted by id.
	pub fn iter(&self) -> impl Iterator<Item = (&str, &Record)> + '_ {
		self.entries.iter().map(|(ID, Record)| (ID.as_str(), Record))
	}

	/// Number of canonical ids with routing provenance.
	pub fn len(&self) -> usize { self.entries.len() }

	/// Whether no routing fact table contributed.
	pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}

use bbtree::unsync::BBTreeMap;