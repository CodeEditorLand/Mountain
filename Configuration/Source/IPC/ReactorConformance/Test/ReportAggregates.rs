//! # LibraryMountain::IPC::ReactorConformance::Test::ReportAggregates: certificates aggregate per surface and family, and only behavioural checks earn Exact

use std::collections::BTreeSet;

use Reactor::{
	Conformance::{OracleKind, Report},
	Routing::Fidelity,
};

#[test]
fn Fn() {
	let First:Report = crate::IPC::ReactorConformance::Report::Fn();

	let Second:Report = crate::IPC::ReactorConformance::Report::Fn();

	assert_eq!(First.suites().len(), 2);

	assert_eq!(
		First.suite("FileSystem::Differential").map(|Suite| Suite.len()),
		Some(First.suites()[0].len())
	);

	assert_eq!(
		First.suite("Routing::Policy").map(|Suite| Suite.len()),
		Some(First.suites()[1].len())
	);

	let Failures:Vec<String> = First
		.suites()
		.iter()
		.flat_map(|Suite| Suite.checks().iter())
		.filter(|Check| !Check.is_passed())
		.map(|Check| format!("{} => {:?}", Check.name, Check.verdict))
		.collect();

	#[cfg(all(feature = "ReactorCommands", feature = "ReactorParity"))]
	assert!(Failures.is_empty(), "conformance failures: {Failures:#?}");

	#[cfg(not(all(feature = "ReactorCommands", feature = "ReactorParity")))]
	assert!(
		!Failures.is_empty(),
		"partial feature builds must report Unsupported checks: {Failures:#?}"
	);

	assert_eq!(
		First.total_checks(),
		First.passed() + First.failed() + First.unsupported() + First.gaps()
	);

	assert!(First.total_checks() > 0);

	#[cfg(all(feature = "ReactorCommands", feature = "ReactorParity"))]
	{
		assert_eq!(First.failed(), 0);

		assert_eq!(First.unsupported(), 0);

		assert_eq!(First.gaps(), 0);

		assert_eq!(First.total_checks(), First.passed());

		assert!(First.is_exact());

		assert_eq!(First.fidelity(), Fidelity::Exact);
	}

	#[cfg(not(all(feature = "ReactorCommands", feature = "ReactorParity")))]
	{
		assert_eq!(First.failed(), 0);

		assert!(First.unsupported() >= 1);

		assert_eq!(First.gaps(), 0);

		assert_eq!(First.total_checks(), First.passed() + First.unsupported());

		assert!(!First.is_exact());

		assert_eq!(First.fidelity(), Fidelity::Unverified);
	}

	// Fresh runs produce identical certificates and counts.
	assert_eq!(First.certificates(), Second.certificates());

	assert_eq!(First.total_checks(), Second.total_checks());

	assert_eq!(First.passed(), Second.passed());

	assert_eq!(First.fidelity(), Second.fidelity());

	let Certificates = First.certificates();

	assert!(!Certificates.is_empty());

	for Pair in Certificates.windows(2) {
		let Ordered = Pair[0].surface < Pair[1].surface
			|| (Pair[0].surface == Pair[1].surface
				&& Pair[0].family < Pair[1].family);

		assert!(
			Ordered,
			"certificates out of order: ({}, {}) then ({}, {})",
			Pair[0].surface, Pair[0].family, Pair[1].surface, Pair[1].family
		);
	}

	assert_eq!(First.certificates(), Certificates);

	let FileSystem_Certificates = First.certificates_for_family("FileSystem");

	let Routing_Certificates = First.certificates_for_family("Routing");

	assert_eq!(
		FileSystem_Certificates.len() + Routing_Certificates.len(),
		Certificates.len()
	);

	assert!(
		FileSystem_Certificates
			.iter()
			.all(|Certificate| Certificate.family == "FileSystem")
	);

	assert!(
		Routing_Certificates
			.iter()
			.all(|Certificate| Certificate.family == "Routing")
	);

	assert!(First.certificates_for_family("Missing").is_empty());

	#[cfg(feature = "ReactorCommands")]
	{
		let Descriptors = crate::IPC::ReactorCommands::Descriptor::All::Fn();

		let Wires:BTreeSet<&'static str> =
			Descriptors.iter().map(|Descriptor| Descriptor.wire).collect();

		assert_eq!(Wires.len(), 6);

		assert_eq!(FileSystem_Certificates.len(), 6);

		for Certificate in &FileSystem_Certificates {
			assert_eq!(Certificate.family, "FileSystem");

			assert_eq!(Certificate.oracle, OracleKind::Behavioural);

			assert!(
				Wires.contains(Certificate.surface.as_str()),
				"unexpected behavioural certificate surface {}",
				Certificate.surface
			);

			assert_eq!(Certificate.failed, 0);

			assert_eq!(Certificate.unsupported, 0);

			assert_eq!(Certificate.gaps, 0);

			assert!(Certificate.checks > 0);

			assert_eq!(Certificate.passed, Certificate.checks);

			assert_eq!(Certificate.suite, "FileSystem::Differential");

			assert!(Certificate.is_exact());

			assert_eq!(Certificate.fidelity(), Fidelity::Exact);

			assert_eq!(
				First.fidelity_for(&Certificate.surface),
				Fidelity::Exact
			);

			assert_eq!(
				First.fidelity_for(Certificate.surface.as_str()),
				Fidelity::Exact
			);
		}

		// Every descriptor wire has both a behavioural FileSystem certificate
		// and a structural Routing certificate; only the behavioural one is
		// exact at family level, while the surface as a whole is Exact.
		for Wire in &Wires {
			let Behavioural = Certificates
				.iter()
				.find(|Certificate| {
					Certificate.surface == *Wire
						&& Certificate.family == "FileSystem"
				})
				.expect("descriptor behavioural certificate");

			assert!(Behavioural.is_exact());

			assert_eq!(Behavioural.fidelity(), Fidelity::Exact);

			let Routing_Certificate = Certificates
				.iter()
				.find(|Certificate| {
					Certificate.surface == *Wire
						&& Certificate.family == "Routing"
				})
				.expect("descriptor routing certificate");

			assert_eq!(Routing_Certificate.oracle, OracleKind::Structural);

			assert_eq!(Routing_Certificate.failed, 0);

			assert_eq!(Routing_Certificate.checks, Routing_Certificate.passed);

			assert!(Routing_Certificate.checks > 0);

			assert!(!Routing_Certificate.is_exact());

			assert_eq!(Routing_Certificate.fidelity(), Fidelity::Unverified);

			assert_eq!(First.fidelity_for(Wire), Fidelity::Exact);
		}

		// Exact surfaces are exactly the six descriptor wires.
		let Exact = crate::IPC::ReactorConformance::Report::ExactSurfaces::Fn();

		let Expected:Vec<String> =
			Wires.iter().map(|Wire| Wire.to_string()).collect();

		assert_eq!(Exact, Expected);
	}

	#[cfg(not(feature = "ReactorCommands"))]
	{
		assert!(FileSystem_Certificates.is_empty());

		assert!(
			crate::IPC::ReactorConformance::Report::ExactSurfaces::Fn()
				.is_empty()
		);
	}

	// Generated non-behavioural surfaces never become Exact from routing
	// structural checks.
	#[cfg(feature = "ReactorParity")]
	{
		use crate::IPC::ReactorParity::Catalog::Catalog;

		let Catalog = Catalog::Current();

		let Behavioural_Surfaces:BTreeSet<String> = FileSystem_Certificates
			.iter()
			.map(|Certificate| Certificate.surface.clone())
			.collect();

		let mut Checked = 0usize;

		for Entry in Catalog.entries() {
			if Behavioural_Surfaces.contains(Entry.surface) {
				continue;
			}

			Checked += 1;

			assert_eq!(
				First.fidelity_for(Entry.surface),
				Fidelity::Unverified,
				"non-behavioural surface {} must stay Unverified",
				Entry.surface
			);

			let Surface_Certificates:Vec<_> = Certificates
				.iter()
				.filter(|Certificate| Certificate.surface == Entry.surface)
				.collect();

			assert!(
				!Surface_Certificates.is_empty(),
				"catalog surface {} has no routing certificate",
				Entry.surface
			);

			for Certificate in Surface_Certificates {
				assert_eq!(
					Certificate.oracle,
					OracleKind::Structural,
					"{} must only have structural coverage",
					Entry.surface
				);

				assert!(!Certificate.is_exact());

				assert_eq!(Certificate.fidelity(), Fidelity::Unverified);
			}
		}

		assert!(
			Checked > 0,
			"catalog has no non-behavioural surfaces to check"
		);

		#[cfg(feature = "Water_Generated")]
		{
			let mut Rpc_Checked = 0usize;

			for Method in crate::Generated::RPC::METHODS {
				if Behavioural_Surfaces.contains(Method.Surface) {
					continue;
				}

				Rpc_Checked += 1;

				assert_eq!(
					First.fidelity_for(Method.Surface),
					Fidelity::Unverified,
					"generated RPC method surface {} must stay Unverified",
					Method.Surface
				);
			}

			for Handler in crate::Generated::RPC::HANDLERS {
				if Behavioural_Surfaces.contains(Handler.Surface) {
					continue;
				}

				Rpc_Checked += 1;

				assert_eq!(
					First.fidelity_for(Handler.Surface),
					Fidelity::Unverified,
					"generated RPC handler surface {} must stay Unverified",
					Handler.Surface
				);
			}

			for Dispatch in crate::Generated::RPC::DISPATCH {
				if Behavioural_Surfaces.contains(Dispatch.Surface) {
					continue;
				}

				Rpc_Checked += 1;

				assert_eq!(
					First.fidelity_for(Dispatch.Surface),
					Fidelity::Unverified,
					"generated RPC dispatch surface {} must stay Unverified",
					Dispatch.Surface
				);
			}

			assert!(Rpc_Checked > 0, "no generated RPC surfaces were checked");
		}
	}

	// Cached views agree with a fresh report and never upgrade structural
	// certificates.
	let Cached = crate::IPC::ReactorConformance::Report::Certificates::Fn();

	assert_eq!(Cached, Certificates);

	assert_eq!(
		Cached,
		crate::IPC::ReactorConformance::Report::Current().certificates()
	);

	assert!(Routing_Certificates.iter().all(|Certificate| {
		Certificate.oracle == OracleKind::Structural
			&& !Certificate.is_exact()
			&& Certificate.fidelity() == Fidelity::Unverified
	}));

	// An empty report certifies nothing.
	let Empty = Report::default();

	assert!(!Empty.is_exact());

	assert_eq!(Empty.fidelity(), Fidelity::Unverified);

	assert_eq!(Empty.fidelity_for("file:readFile"), Fidelity::Unverified);

	assert!(Empty.certificates().is_empty());
}
