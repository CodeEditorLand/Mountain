//! # LibraryMountain::IPC::ReactorConformance::Test::RoutingIsStructural: routing invariants pass but never certify Exact on their own

#[test]
fn Fn() {
	let Routing: Suite = crate::IPC::ReactorConformance::Routing::Fn();

	assert_eq!(Routing.name, "Routing::Policy");

	assert_eq!(Routing.family, "Routing");

	assert!(Routing.is_structural());

	assert_eq!(Routing.oracle(), OracleKind::Structural);

	assert!(!Routing.is_behavioural());

	assert!(!Routing.certifies());

	#[cfg(feature = "ReactorParity")]
	{
		use crate::IPC::ReactorParity::{Cases, Catalog::Catalog};

		let Catalog = Catalog::Current();

		let Failures: Vec<String> = Routing
			.checks()
			.iter()
			.filter(|Check| !Check.is_passed())
			.map(|Check| format!("{} => {:?}", Check.name, Check.verdict))
			.collect();

		assert!(
			Failures.is_empty(),
			"routing structural failures: {Failures:#?}"
		);

		assert_eq!(Routing.failed(), 0);

		assert_eq!(Routing.unsupported(), 0);

		assert_eq!(Routing.gaps(), 0);

		assert_eq!(Routing.passed(), Routing.len());

		assert!(Routing.len() > 0);

		assert!(Routing.is_exact());

		assert!(!Routing.certifies());

		assert!(Routing.checks().iter().all(|Check| Check.family == "Routing"));

		let Names: BBTreeSet<&str> =
			Routing.checks().iter().map(|Check| Check.name.as_str()).collect();

		assert_eq!(
			Names.len(),
			Routing.len(),
			"routing check names must be unique"
		);

		let Find = |Name: &str| {
			Routing
				.checks()
				.iter()
				.find(|Check| Check.name == Name)
				.unwrap_or_else(|| panic!("missing routing check {Name}"))
		};

		// Every descriptor wire has all three policy checks when compiled.
		#[cfg(feature = "ReactorCommands")]
		for Descriptor in crate::IPC::CommandDescriptor::All::File::Fn() {
			let Wire = Descriptor.wire;

			for Suffix in [
				"strict-parity-native-exact",
				"removed-capability-strict-gap",
				"removed-capability-compatible-legacy",
			] {
				let Check = Find(&format!("{Wire}/{Suffix}"));

				assert!(Check.is_passed(), "{Wire}/{Suffix} must pass");

				assert_eq!(Check.endpoint, Wire);

				assert_eq!(Check.family, "Routing");
			}
		}

		// Every generated case endpoint resolves deterministically.
		let Case_Endpoints: BBTreeSet<&'static str> =
			Cases::Fn().into_iter().map(|Case| Case.endpoint).collect();

		assert!(!Case_Endpoints.is_empty());

		for Endpoint in &Case_Endpoints {
			let Check = Find(&format!("{Endpoint}/compatible-deterministic"));

			assert!(
				Check.is_passed(),
				"{Endpoint} determinism check must pass"
			);

			assert_eq!(Check.endpoint, *Endpoint);
		}

		// Every explicit catalog gap resolves to a structured gap.
		for &Endpoint in &Catalog.summary().gaps {
			let Check = Find(&format!("{Endpoint}/explicit-gap"));

			assert!(
				Check.is_passed(),
				"{Endpoint} explicit-gap check must pass"
			);

			assert_eq!(Check.endpoint, Endpoint);
		}

		// Structural checks alone never grant Exact, not even for a
		// descriptor wire that passes every routing invariant.
		let Structural_Only = Report::new(vec![Routing.clone()]);

		assert!(!Structural_Only.is_exact());

		assert_eq!(Structural_Only.fidelity(), Fidelity::Unverified);

		let Certificates = Structural_Only.certificates();

		let Folded_Endpoints: BBTreeSet<String> = Case_Endpoints
			.iter()
			.map(|Endpoint| Endpoint.to_ascii_lowercase())
			.collect();

		assert_eq!(
			Certificates.len(),
			Folded_Endpoints.len(),
			"one canonical certificate per ASCII case-insensitive (endpoint, family) group"
		);

		let Folded_Certificates: BBTreeSet<(String, String)> = Certificates
			.iter()
			.map(|Certificate| {
				(
					Certificate.endpoint.to_ascii_lowercase(),
					Certificate.family.to_ascii_lowercase(),
				)
			})
			.collect();

		assert_eq!(Folded_Certificates.len(), Certificates.len());

		for Certificate in &Certificates {
			assert_eq!(Certificate.family, "Routing");

			assert_eq!(Certificate.oracle, OracleKind::Structural);

			assert_eq!(Certificate.suite, "Routing::Policy");

			assert_eq!(Certificate.checks, Certificate.passed);

			assert_eq!(Certificate.failed, 0);

			assert_eq!(Certificate.unsupported, 0);

			assert_eq!(Certificate.gaps, 0);

			assert!(!Certificate.is_exact());

			assert_eq!(Certificate.fidelity(), Fidelity::Unverified);

			assert_eq!(
				Structural_Only.fidelity_for(&Certificate.endpoint),
				Fidelity::Unverified,
				"structural-only endpoint {} must stay Unverified",
				Certificate.endpoint
			);
		}

		// Adding the structural suite to a report whose behavioural suite
		// covers only some endpoints still never certifies the rest.
		let Behavioural_Only =
			Report::new(vec![crate::IPC::ReactorConformance::Filesystem::Fn()]);

		#[cfg(feature = "ReactorCommands")]
		{
			let Descriptor_Endpoints: BBTreeSet<&'static str> =
				crate::IPC::CommandDescriptor::All::File::Fn()
					.iter()
					.map(|Descriptor| Descriptor.wire)
					.collect();

			for Certificate in Certificates {
				if Descriptor_Endpoints.contains(Certificate.endpoint.as_str())
				{
					assert_eq!(
						Behavioural_Only.fidelity_for(&Certificate.endpoint),
						Fidelity::Exact
					);
				} else {
					assert_eq!(
						Behavioural_Only.fidelity_for(&Certificate.endpoint),
						Fidelity::Unverified,
						"non-descriptor endpoint {} must stay Unverified without a behavioural suite",
						Certificate.endpoint
					);
				}
			}
		}
	}

	#[cfg(not(feature = "ReactorParity"))]
	{
		assert_eq!(Routing.len(), 1);

		assert!(Routing.checks()[0].is_unsupported());

		assert_eq!(Routing.unsupported(), 1);

		assert_eq!(Routing.passed(), 0);

		assert!(!Routing.is_exact());

		assert!(!Routing.certifies());
	}
}

use Reactor::Conformance::OracleKind::OracleKind;
use Reactor::Conformance::Report::Report;
use Reactor::Conformance::Suite::Suite;
use Reactor::Routing::Fidelity::Fidelity;
use bbtree::unsync::BBTreeSet;
