//! # LibraryMountain::IPC::ReactorParity::Test::CatalogCoversGeneratedRows: every generated row is a catalog endpoint with its provenance

#[test]
fn Fn() {
	let Catalog = Catalog::Current();

	// Every raw generated row is a case carrying its own provenance bit.
	let Cases = Cases::Fn();

	let mut Expected_Endpoints: BBTreeSet<&'static str> = BBTreeSet::new();

	for Case in &Cases {
		let Entry = Catalog.find(Case.endpoint).unwrap_or_else(|| {
			panic!("catalog missing generated endpoint {}", Case.endpoint)
		});

		assert!(
			Entry.sources.contains(Case.sources),
			"endpoint {} missing provenance {:?}",
			Case.endpoint,
			Case.sources
		);

		assert!(
			!Entry.owner.is_empty(),
			"endpoint {} has an empty owner",
			Case.endpoint
		);

		Expected_Endpoints.insert(Case.endpoint);
	}

	assert_eq!(Cases::Iter().count(), Cases.len());

	assert_eq!(Catalog.entries().len(), Expected_Endpoints.len());

	assert_eq!(Catalog.plan().len(), Expected_Endpoints.len());

	for Entry in Catalog.entries() {
		assert!(
			Expected_Endpoints.contains(Entry.endpoint),
			"catalog endpoint {} is not produced by any generated table",
			Entry.endpoint
		);
	}

	// Table lengths agree with the generated constants and the case stream.
	let mut Row_Count = crate::EffectClaims::All().len();

	#[cfg(feature = "Surface_Generated")]
	{
		use crate::Generated::RPC;

		assert_eq!(RPC::HANDLERS.len(), RPC::COUNT);

		assert_eq!(RPC::METHODS.len(), RPC::METHOD_COUNT);

		assert_eq!(RPC::DISPATCH.len(), RPC::DISPATCH_COUNT);

		assert_eq!(RPC::GAPS.len(), RPC::GAP_COUNT);

		Row_Count += RPC::COUNT
			+ RPC::METHOD_COUNT
			+ RPC::DISPATCH_COUNT
			+ RPC::GAP_COUNT;
	}

	Row_Count += Support::Descriptor_Count();

	assert_eq!(Cases.len(), Row_Count);

	assert!(!crate::EffectClaims::All().is_empty());

	#[cfg(feature = "ReactorCommands")]
	assert!(Support::Descriptor_Count() > 0);

	// Every entry is sorted, mirrored by the plan and provenance-consistent.
	let mut Previous: Option<&'static str> = None;

	for Entry in Catalog.entries() {
		if let Some(Previous) = Previous {
			assert!(
				Previous < Entry.endpoint,
				"entries out of order: {} >= {}",
				Previous,
				Entry.endpoint
			);
		}

		Previous = Some(Entry.endpoint);

		let Endpoint =
			Catalog.plan().find(Entry.endpoint).unwrap_or_else(|| {
				panic!("plan missing endpoint {}", Entry.endpoint)
			});

		assert_eq!(Endpoint.owner, Entry.owner);

		assert_eq!(Endpoint.contract, Entry.contract);

		assert_eq!(Endpoint.candidates, Entry.candidates);

		assert_eq!(Endpoint.required, Fidelity::Unverified);

		assert!(
			Support::Candidates_Unique(&Entry.candidates),
			"duplicate candidates on {}",
			Entry.endpoint
		);

		assert!(
			!Entry.sources.is_empty(),
			"endpoint {} has no provenance",
			Entry.endpoint
		);

		assert_eq!(Catalog.sources_of(Entry.endpoint), Some(Entry.sources));

		if Entry.sources.contains(Source::Descriptor) {
			assert_eq!(Entry.contract.kind, Kind::Request);
		} else {
			assert_eq!(
				Entry.contract.kind,
				Kind::Unknown,
				"non-descriptor endpoint {} must stay conservative",
				Entry.endpoint
			);
		}

		if Entry.sources.contains(Source::RPCGap) {
			assert!(
				Entry.candidates.is_empty(),
				"gap endpoint {} must not keep candidates",
				Entry.endpoint
			);
		}
	}

	// Rest effect claims: one legacy track candidate, owner = first domain.
	let mut Claim_Owners: BBTreeMap<&'static str, &'static str> =
		BBTreeMap::new();

	for &Row in crate::EffectClaims::All() {
		let (Method, _) = crate::EffectClaims::Method_Of(Row);

		let Domain = crate::EffectClaims::Domain_Of(Row);

		Claim_Owners.entry(Method).or_insert(Domain);
	}

	for (Method, Domain) in &Claim_Owners {
		let Entry = Catalog.find(Method).expect("effect claim endpoint");

		assert_eq!(Entry.owner, *Domain, "effect claim owner for {}", Method);

		assert!(Entry.sources.contains(Source::EffectClaim));

		assert!(
			Entry.candidates.iter().any(|Candidate| {
				Candidate.route == Route::Legacy
					&& Candidate.implementation == "effect-claims:track"
					&& Candidate.fidelity == Fidelity::Unverified
					&& Candidate.capability.is_none()
			}),
			"effect claim candidate missing for {}",
			Method
		);
	}

	#[cfg(feature = "Surface_Generated")]
	{
		use crate::Generated::RPC;

		for Method in RPC::METHODS {
			let Entry = Catalog.find(Method.Surface).expect("method endpoint");

			assert!(Entry.sources.contains(Source::RPCMethod));

			assert_eq!(Entry.owner, Method.Shape);

			if Entry.sources.contains(Source::RPCGap) {
				continue;
			}

			let (Expected_Route, Implementation) = match Method.Side {
				"ExtHost" => (Route::Delegate, "generated:ext-host"),

				"MainThread" => (Route::Native, "generated:main-thread"),

				_ => (Route::Generic, "generated:other"),
			};

			assert!(
				Entry.candidates.iter().any(|Candidate| {
					Candidate.route == Expected_Route
						&& Candidate.implementation == Implementation
						&& Candidate.fidelity == Fidelity::Unverified
						&& Candidate.capability.is_none()
				}),
				"side candidate {} missing for {}",
				Implementation,
				Method.Surface
			);

			let Has_Dispatch =
				RPC::Dispatch_Method(Method.Shape, Method.Method).is_some()
					|| RPC::Find_Dispatch(Method.Surface).is_some();

			assert_eq!(
				Entry.candidates.iter().any(|Candidate| {
					Candidate.route == Route::Native
						&& Candidate.implementation == "generated:dispatch"
						&& Candidate.fidelity == Fidelity::Unverified
						&& Candidate.capability.is_none()
				}),
				Has_Dispatch,
				"dispatch candidate mismatch for {}",
				Method.Surface
			);

			if Has_Dispatch {
				assert_eq!(
					Entry.candidates[0].implementation, "generated:dispatch",
					"dispatch candidate must lead for {}",
					Method.Surface
				);
			} else {
				assert_eq!(
					Entry.candidates[0].implementation, Implementation,
					"side candidate must lead for {}",
					Method.Surface
				);
			}
		}

		for Dispatch in RPC::DISPATCH {
			let Entry =
				Catalog.find(Dispatch.Surface).expect("dispatch endpoint");

			assert!(Entry.sources.contains(Source::RPCDispatch));

			assert_eq!(Entry.owner, Dispatch.Shape);

			assert!(Entry.candidates.iter().any(|Candidate| {
				Candidate.route == Route::Native
					&& Candidate.implementation == "generated:dispatch"
					&& Candidate.fidelity == Fidelity::Unverified
					&& Candidate.capability.is_none()
			}));
		}

		for Handler in RPC::HANDLERS {
			let Entry =
				Catalog.find(Handler.Surface).expect("handler endpoint");

			assert!(Entry.sources.contains(Source::RPCHandler));

			assert_eq!(Entry.owner, Handler.Shape);

			if Entry.sources.contains(Source::RPCGap) {
				continue;
			}

			let (Expected_Route, Implementation) = match Handler.Side {
				"ExtHost" => (Route::Delegate, "generated:ext-host"),

				"MainThread" => (Route::Native, "generated:main-thread"),

				_ => (Route::Generic, "generated:other"),
			};

			assert!(
				Entry.candidates.iter().any(|Candidate| {
					Candidate.route == Expected_Route
						&& Candidate.implementation == Implementation
						&& Candidate.fidelity == Fidelity::Unverified
				}),
				"handler candidate {} missing for {}",
				Implementation,
				Handler.Surface
			);
		}

		for Gap in RPC::GAPS {
			let Entry = Catalog.find(Gap.Surface).expect("gap endpoint");

			assert!(Entry.sources.contains(Source::RPCGap));

			assert_eq!(Entry.owner, Gap.Shape);

			assert!(
				Entry.candidates.is_empty(),
				"gap {} must have no candidates",
				Gap.Surface
			);

			assert!(Entry.is_gap());

			assert_eq!(Entry.contract.kind, Kind::Unknown);
		}
	}

	#[cfg(feature = "ReactorCommands")]
	{
		use crate::IPC::CommandDescriptor::All::File as All;

		for Descriptor in All::Fn() {
			let Entry =
				Catalog.find(Descriptor.wire).expect("descriptor endpoint");

			assert!(Entry.sources.contains(Source::Descriptor));

			assert_eq!(Entry.owner, "ReactorCommands");

			// Read-only verbs keep `ReadOnlyRequest`; every other verb
			// (including the mutating delete/rename/move/mkdir/copy/clone
			// wires) is a mutating `Request`.
			let Verb =
				Descriptor.wire.rsplit(':').next().unwrap_or(Descriptor.wire);

			assert_eq!(
				Entry.contract,
				if ["read", "stat", "exists", "realpath"]
					.iter()
					.any(|Prefix| Verb.starts_with(*Prefix))
				{
					Contract::ReadOnlyRequest()
				} else {
					Contract::Request()
				},
				"descriptor contract for {}",
				Descriptor.wire
			);

			assert_eq!(
				Entry.candidates.len(),
				2,
				"descriptor {} candidates",
				Descriptor.wire
			);

			assert_eq!(Entry.candidates[0].route, Route::Native);

			assert_eq!(
				Entry.candidates[0].implementation,
				"reactor-commands:native"
			);

			assert_eq!(Entry.candidates[0].fidelity, Fidelity::Exact);

			assert_eq!(
				Entry.candidates[0].capability,
				Some(Descriptor.capability)
			);

			assert_eq!(Entry.candidates[1].route, Route::Legacy);

			assert_eq!(Entry.candidates[1].implementation, "legacy:ipc");

			assert_eq!(Entry.candidates[1].fidelity, Fidelity::Unverified);

			assert_eq!(Entry.candidates[1].capability, None);

			assert!(!Entry.is_gap());
		}
	}
}

use Reactor::Routing::Contract::Contract;
use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Kind::Kind;
use Reactor::Routing::Route::Route;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{
	super::{Cases, Catalog::Catalog, Source::Source},
	Support,
};
