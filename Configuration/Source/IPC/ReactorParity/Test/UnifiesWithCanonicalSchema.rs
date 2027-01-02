//! # LibraryMountain::IPC::ReactorParity::Test::UnifiesWithCanonicalSchema: catalog is a projection of the canonical schema
//!
//! ## Contract
//!
//! - Every catalog entry resolves to a canonical schema descriptor and to one
//!   provenance record; `sources` equals the independently mapped provenance
//!   flags and `owner` equals the record owner.
//! - The catalog endpoint set equals the provenance id set equals the set of
//!   endpoints named by the live fact tables (Rest effect claims, Generated RPC
//!   methods, dispatch, handlers and gaps, and compiled command descriptors).
//! - No fact table contributes a endpoint missing from the canonical schema,
//!   and no provenance record names an id missing from the schema or catalog.
//! - Descriptor-backed entries carry the canonical descriptor contract,
//!   capability and owner; gap entries carry no candidates.
//!
//! ## Limits
//!
//! - Compiled only when `ReactorSchema` is enabled (all `ReactorBackend`
//!   builds); a standalone `ReactorParity` build uses the gated table-direct
//!   fallback and does not compile this test.

/// Independently map schema provenance flags to parity provenance flags.
fn Expected_Sources(Sources: SchemaSources) -> Source {
	let mut Out = Source::None();

	for (Schema, Parity) in [
		(SchemaSources::EffectClaim, Source::EffectClaim),
		(SchemaSources::RPCMethod, Source::RPCMethod),
		(SchemaSources::RPCDispatch, Source::RPCDispatch),
		(SchemaSources::RPCHandler, Source::RPCHandler),
		(SchemaSources::RPCGap, Source::RPCGap),
		(SchemaSources::Descriptor, Source::Descriptor),
	] {
		if Sources.contains(Schema) {
			Out = Out.union(Parity);
		}
	}

	Out
}

#[test]
fn Fn() {
	let Catalog = Catalog::Current();

	let Schema = Canonical::Current();

	let Provenance = Canonical::Provenance();

	// One provenance record per catalog endpoint: the catalog is exactly the
	// canonical descriptors that carry routing provenance.
	assert_eq!(Catalog.entries().len(), Provenance.len());

	assert_eq!(Catalog.plan().len(), Provenance.len());

	let Entry_Endpoints: BBTreeSet<&str> =
		Catalog.entries().iter().map(|Entry| Entry.endpoint).collect();

	let Provenance_IDs: BBTreeSet<&str> =
		Provenance.iter().map(|(ID, _)| ID).collect();

	assert_eq!(Entry_Endpoints, Provenance_IDs);

	// Every catalog entry matches one canonical descriptor and provenance.
	for Entry in Catalog.entries() {
		let Descriptor = Schema.find(Entry.endpoint).unwrap_or_else(|| {
			panic!(
				"canonical schema is missing catalog endpoint {}",
				Entry.endpoint
			)
		});

		assert_eq!(Descriptor.id, Entry.endpoint);

		let Record = Provenance.get(Entry.endpoint).unwrap_or_else(|| {
			panic!(
				"canonical provenance is missing catalog endpoint {}",
				Entry.endpoint
			)
		});

		assert_eq!(Entry.owner, Record.owner.as_str());

		assert_eq!(Entry.sources, Expected_Sources(Record.sources));

		assert!(!Entry.sources.is_empty());

		if Entry.sources.contains(Source::Descriptor) {
			assert_eq!(Descriptor.mechanism, Mechanism::Descriptor);

			assert_eq!(Entry.owner, "ReactorCommands");

			assert_eq!(Entry.contract, Descriptor.contract);

			assert_eq!(Entry.candidates.len(), 2);

			assert_eq!(Entry.candidates[0].capability, Descriptor.capability);
		} else {
			assert_eq!(Entry.contract.kind, Reactor::Routing::Kind::Kind::Unknown);
		}

		if Entry.sources.contains(Source::RPCGap) {
			assert!(Entry.candidates.is_empty());
		}

		assert_eq!(Catalog.sources_of(Entry.endpoint), Some(Entry.sources));
	}

	// Every provenance id resolves in the canonical schema.
	for (ID, Record) in Provenance.iter() {
		assert!(
			Schema.find(ID).is_some(),
			"provenance id {ID} is missing from the canonical schema"
		);

		assert!(!Record.owner.is_empty());

		assert!(!Record.sources.is_empty());

		let Entry = Catalog.find(ID).unwrap_or_else(|| {
			panic!("provenance id {ID} is missing from the catalog")
		});

		assert_eq!(Entry.owner, Record.owner.as_str());

		assert_eq!(Entry.sources, Expected_Sources(Record.sources));
	}

	// No fact table contributes a endpoint outside the schema or catalog.
	let mut Fact_Rows: BBTreeSet<(&'static str, Source)> = BBTreeSet::new();

	for &Row in crate::EffectClaims::All() {
		Fact_Rows.insert((
			crate::EffectClaims::Method_Of(Row).0,
			Source::EffectClaim,
		));
	}

	#[cfg(feature = "Surface_Generated")]
	{
		use crate::Generated::RPC;

		for Method in RPC::METHODS {
			Fact_Rows.insert((Method.Surface, Source::RPCMethod));
		}

		for Dispatch in RPC::DISPATCH {
			Fact_Rows.insert((Dispatch.Surface, Source::RPCDispatch));
		}

		for Handler in RPC::HANDLERS {
			Fact_Rows.insert((Handler.Surface, Source::RPCHandler));
		}

		for Gap in RPC::GAPS {
			Fact_Rows.insert((Gap.Surface, Source::RPCGap));
		}
	}

	#[cfg(feature = "ReactorCommands")]
	for Descriptor in crate::IPC::CommandDescriptor::All::File::Fn() {
		Fact_Rows.insert((Descriptor.wire, Source::Descriptor));
	}

	let Fact_Endpoints: BBTreeSet<&str> =
		Fact_Rows.iter().map(|(Endpoint, _)| *Endpoint).collect();

	assert_eq!(Fact_Endpoints, Entry_Endpoints);

	for (Endpoint, Source_Flag) in &Fact_Rows {
		let Endpoint = *Endpoint;

		assert_eq!(
			Schema
				.find(Endpoint)
				.unwrap_or_else(|| {
					panic!(
						"fact table endpoint {Endpoint} is missing from the schema"
					)
				})
				.id
				.as_str(),
			Endpoint
		);

		assert!(
			Catalog
				.find(Endpoint)
				.unwrap_or_else(|| {
					panic!(
						"fact table endpoint {Endpoint} is missing from the catalog"
					)
				})
				.sources
				.contains(*Source_Flag),
			"endpoint {Endpoint} missing provenance {Source_Flag:?}"
		);
	}

	// A fresh build projects the same entries as the process singleton.
	assert_eq!(Catalog::Build().entries(), Catalog.entries());
}

use Reactor::Schema::Mechanism::Mechanism;
use bbtree::unsync::BBTreeSet;

use crate::IPC::ReactorSchema::{
	Canonical::Canonical,
	Provenance::Sources as SchemaSources,
};
use super::super::{Catalog::Catalog, Source::Source};
