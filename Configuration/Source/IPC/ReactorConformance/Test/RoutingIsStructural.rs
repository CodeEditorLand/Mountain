//! # LibraryMountain::IPC::ReactorConformance::Test::RoutingIsStructural: routing invariants pass but never certify Exact on their own

use std::collections::BTreeSet;

use Reactor::{
	Conformance::{OracleKind, Report, Suite},
	Routing::Fidelity,
};

#[test]
fn Fn() {

	let Routing:Suite = crate::IPC::ReactorConformance::Routing::Fn();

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

		let Failures:Vec<String> = Routing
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

		let Names:BTreeSet<&str> =
			Routing.checks().iter().map(|Check| Check.name.as_str()).collect();

		assert_eq!(
			Names.len(),

			Routing.len(),

			"routing check names must be unique"
		);

		let Find = |Name:&str| {
			Routing
				.checks()
				.iter()
				.find(|Check| Check.name == Name)
				.unwrap_or_else(|| panic!("missing routing check {Name}"))
		};

		// Every descriptor wire has all three policy checks when compiled.
		#[cfg(feature = "ReactorCommands")]
		for Descriptor in crate::IPC::ReactorCommands::Descriptor::All::Fn() {
			let Wire = Descriptor.wire;

			for Suffix in [
				"strict-parity-native-exact",

				"removed-capability-strict-gap",

				"removed-capability-compatible-legacy",
			] {
				let Check = Find(&format!("{Wire}/{Suffix}"));

				assert!(Check.is_passed(), "{Wire}/{Suffix} must pass");

				assert_eq!(Check.surface, Wire);

				assert_eq!(Check.family, "Routing");
			}
		}

		// Every generated case surface resolves deterministically.
		let Case_Surfaces:BTreeSet<&'static str> =
			Cases::Fn().into_iter().map(|Case| Case.surface).collect();

		assert!(!Case_Surfaces.is_empty());

		for Surface in &Case_Surfaces {
			let Check = Find(&format!("{Surface}/compatible-deterministic"));

			assert!(Check.is_passed(), "{Surface} determinism check must pass");

			assert_eq!(Check.surface, *Surface);
		}

		// Every explicit catalog gap resolves to a structured gap.
		for &Surface in &Catalog.summary().gaps {
			let Check = Find(&format!("{Surface}/explicit-gap"));

			assert!(
				Check.is_passed(),

				"{Surface} explicit-gap check must pass"
			);

			assert_eq!(Check.surface, Surface);
		}

		// Structural checks alone never grant Exact, not even for a
		// descriptor wire that passes every routing invariant.
		let Structural_Only = Report::new(vec![Routing.clone()]);

		assert!(!Structural_Only.is_exact());

		assert_eq!(Structural_Only.fidelity(), Fidelity::Unverified);

		let Certificates = Structural_Only.certificates();

		let Folded_Surfaces:BTreeSet<String> = Case_Surfaces
			.iter()
			.map(|Surface| Surface.to_ascii_lowercase())
			.collect();

		assert_eq!(
			Certificates.len(),

			Folded_Surfaces.len(),

			"one canonical certificate per ASCII case-insensitive (surface, family) group"
		);

		let Folded_Certificates:BTreeSet<(String, String)> = Certificates
			.iter()
			.map(|Certificate| {
				(
					Certificate.surface.to_ascii_lowercase(),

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
				Structural_Only.fidelity_for(&Certificate.surface),

				Fidelity::Unverified,

				"structural-only surface {} must stay Unverified",

				Certificate.surface
			);
		}

		// Adding the structural suite to a report whose behavioural suite
		// covers only some surfaces still never certifies the rest.
		let Behavioural_Only =
			Report::new(vec![crate::IPC::ReactorConformance::Filesystem::Fn()]);

		#[cfg(feature = "ReactorCommands")]
		{
			let Descriptor_Surfaces:BTreeSet<&'static str> =
				crate::IPC::ReactorCommands::Descriptor::All::Fn()
					.iter()
					.map(|Descriptor| Descriptor.wire)
					.collect();

			for Certificate in Certificates {
				if Descriptor_Surfaces.contains(Certificate.surface.as_str()) {
					assert_eq!(
						Behavioural_Only.fidelity_for(&Certificate.surface),

						Fidelity::Exact
					);
				} else {
					assert_eq!(
						Behavioural_Only.fidelity_for(&Certificate.surface),

						Fidelity::Unverified,

						"non-descriptor surface {} must stay Unverified without a behavioural suite",

						Certificate.surface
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
