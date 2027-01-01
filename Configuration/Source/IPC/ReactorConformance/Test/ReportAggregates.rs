//! # LibraryMountain::IPC::ReactorConformance::Test::ReportAggregates: certificates aggregate per endpoint and family, and only behavioural checks earn Exact


use Reactor::{
	Conformance::{OracleKind, Report},
	Routing::Fidelity,
};

#[test]
fn Fn() {

	let Families = crate::IPC::ReactorConformance::State::Families();

	let State_Suites = crate::IPC::ReactorConformance::State::Suites();

	let Providers_Suite = crate::IPC::ReactorConformance::Providers::Fn();

	let RPC_Suite = crate::IPC::ReactorConformance::RPC::Fn();

	let VSCode_Suites = crate::IPC::ReactorConformance::VSCode::Suites();

	let DomainCommands_Suite =
		crate::IPC::ReactorConformance::DomainCommands::Fn();

	let First:Report = crate::IPC::ReactorConformance::Report::Fn();

	let Second:Report = crate::IPC::ReactorConformance::Report::Fn();

	assert_eq!(
		First.suites().len(),

		2 + Families.len() + VSCode_Suites.len() + 3
	);

	assert_eq!(
		First.suite("FileSystem::Differential").map(|Suite| Suite.len()),

		Some(First.suites()[0].len())
	);

	assert_eq!(
		First.suite("Routing::Policy").map(|Suite| Suite.len()),

		Some(First.suites()[1].len())
	);

	for (Index, Family) in Families.iter().enumerate() {
		assert_eq!(First.suites()[2 + Index].name, format!("State::{Family}"));

		assert_eq!(First.suites()[2 + Index], State_Suites[Index]);
	}

	// VS Code-derived oracle suites follow the state families.
	for (Index, Suite) in VSCode_Suites.iter().enumerate() {
		assert_eq!(First.suites()[2 + Families.len() + Index], *Suite);
	}

	// DomainCommands, Providers and RPC suites are appended after the oracle
	// suites.
	assert_eq!(
		First.suites()[2 + Families.len() + VSCode_Suites.len()],

		DomainCommands_Suite
	);

	assert_eq!(
		First.suites()[2 + Families.len() + VSCode_Suites.len() + 1],

		Providers_Suite
	);

	assert_eq!(
		First.suites()[2 + Families.len() + VSCode_Suites.len() + 2],

		RPC_Suite
	);

	assert_eq!(
		DomainCommands_Suite.name,

		"DomainCommands::DescriptorsAndProactor"
	);

	assert_eq!(DomainCommands_Suite.family, "DomainCommands");

	assert_eq!(Providers_Suite.name, "Providers::CatalogAndProactor");

	assert_eq!(Providers_Suite.family, "Providers");

	assert_eq!(RPC_Suite.name, "RPC::InboundSafety");

	assert_eq!(RPC_Suite.family, "RPC");

	assert!(DomainCommands_Suite.is_behavioural());

	assert!(Providers_Suite.is_behavioural());

	assert!(RPC_Suite.is_behavioural());

	let Failures:Vec<String> = First
		.suites()
		.iter()
		.flat_map(|Suite| Suite.checks().iter())
		.filter(|Check| !Check.is_passed())
		.map(|Check| format!("{} => {:?}", Check.name, Check.verdict))
		.collect();

	// Every compiled check must pass; only missing features produce
	// `Unsupported` checks, never failures or gaps.
	assert_eq!(First.failed(), 0, "conformance failures: {Failures:#?}");

	assert_eq!(First.gaps(), 0, "conformance gaps: {Failures:#?}");

	assert_eq!(
		First.total_checks(),

		First.passed() + First.failed() + First.unsupported() + First.gaps()
	);

	assert!(First.total_checks() > 0);

	if First.unsupported() == 0 {
		assert_eq!(First.total_checks(), First.passed());

		assert!(First.is_exact());

		assert_eq!(First.fidelity(), Fidelity::Exact);
	} else {
		assert!(!Failures.is_empty(), "missing features must be reported");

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
		assert!(
			(Pair[0].endpoint < Pair[1].endpoint
				|| (Pair[0].endpoint == Pair[1].endpoint
					&& Pair[0].family < Pair[1].family)),

			"certificates out of order: ({}, {}) then ({}, {})",

			Pair[0].endpoint,

			Pair[0].family,

			Pair[1].endpoint,

			Pair[1].family
		);
	}

	let Folded_Pairs:BBTreeSet<(String, String)> = Certificates
		.iter()
		.map(|Certificate| {
			(
				Certificate.endpoint.to_ascii_lowercase(),

				Certificate.family.to_ascii_lowercase(),
			)
		})
		.collect();

	assert_eq!(
		Folded_Pairs.len(),

		Certificates.len(),

		"one canonical certificate per ASCII case-insensitive (endpoint, family) group"
	);

	assert_eq!(First.certificates(), Certificates);

	let FileSystem_Certificates = First.certificates_for_family("FileSystem");

	let Routing_Certificates = First.certificates_for_family("Routing");

	let DomainCommands_Certificates =
		First.certificates_for_family("DomainCommands");

	let State_Certificates:Vec<_> = Certificates
		.iter()
		.filter(|Certificate| Families.contains(&Certificate.family.as_str()))
		.cloned()
		.collect();

	let Providers_Certificates = First.certificates_for_family("Providers");

	let RPC_Certificates = First.certificates_for_family("RPC");

	let VSCode_Certificates:Vec<_> = Certificates
		.iter()
		.filter(|Certificate| Certificate.family.starts_with("VSCode::"))
		.cloned()
		.collect();

	assert_eq!(
		FileSystem_Certificates.len()
			+ Routing_Certificates.len()
			+ DomainCommands_Certificates.len()
			+ State_Certificates.len()
			+ VSCode_Certificates.len()
			+ Providers_Certificates.len()
			+ RPC_Certificates.len(),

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

	assert!(
		DomainCommands_Certificates
			.iter()
			.all(|Certificate| Certificate.family == "DomainCommands")
	);

	assert!(
		Providers_Certificates
			.iter()
			.all(|Certificate| Certificate.family == "Providers")
	);

	assert!(
		RPC_Certificates.iter().all(|Certificate| Certificate.family == "RPC")
	);

	assert!(
		VSCode_Certificates
			.iter()
			.all(|Certificate| Certificate.family.starts_with("VSCode::"))
	);

	assert!(First.certificates_for_family("Missing").is_empty());

	// Expected exact endpoints: every endpoint of every certifying behavioural
	// suite (descriptor wires with a passing oracle and passing state suites).
	let mut Expected:Vec<String> = First
		.suites()
		.iter()
		.filter(|Suite| Suite.is_behavioural() && Suite.certifies())
		.flat_map(|Suite| {
			Suite
				.checks()
				.iter()
				.map(|Check| Check.endpoint.clone())
				.collect::<Vec<_>>()
		})
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect();

	Expected.sort();

	// The wave-5 and wave-6 state families contribute their endpoints to the
	// expected exact set automatically once their behavioural suites certify.
	#[cfg(feature = "ReactorBackend")]
	{
		for Family in [
			"DomainCommands",

			"LifecyclePhase",

			"TestProviderState",

			"TreeViews",

			"Webviews",

			"ScannedExtensions",

			"ProviderRegistration",

			"Providers",

			"RPC",

			"MainThreadCore",

			"EditorState",

			"TestingState",

			"ChatState",

			"LanguageModelState",

			"NotebookState",

			"ServiceState",

			"Mementos",

			"ExtensionMetadata",
		] {
			assert!(
				Expected
					.iter()
					.any(|Endpoint| Endpoint.starts_with(&format!("{Family}::"))),

				"expected exact endpoints must include {Family}"
			);
		}
	}

	// Providers and RPC certificates are behavioural and either fully exact or
	// explicitly unsupported when their reactor feature is not compiled.
	for (Family, Suite) in [
		("DomainCommands", &DomainCommands_Suite),

		("Providers", &Providers_Suite),

		("RPC", &RPC_Suite),
	] {
		let Family_Certificates = First.certificates_for_family(Family);

		assert!(!Family_Certificates.is_empty());

		for Certificate in &Family_Certificates {
			assert_eq!(Certificate.oracle, OracleKind::Behavioural);

			assert_eq!(Certificate.failed, 0);

			assert_eq!(Certificate.gaps, 0);

			assert_eq!(Certificate.suite, Suite.name);

			let Named_Suite = First
				.suite(&Certificate.suite)
				.expect("providers/rpc suite named on certificate");

			assert!(Named_Suite.is_behavioural());

			if Named_Suite.certifies() {
				assert!(Certificate.is_exact());

				assert_eq!(Certificate.fidelity(), Fidelity::Exact);

				assert_eq!(Certificate.passed, Certificate.checks);

				assert_eq!(Certificate.unsupported, 0);

				assert_eq!(
					First.fidelity_for(&Certificate.endpoint),

					Fidelity::Exact
				);
			} else {
				assert_eq!(Certificate.unsupported, Certificate.checks);

				assert!(!Certificate.is_exact());

				assert_eq!(Certificate.fidelity(), Fidelity::Unverified);

				assert_eq!(
					First.fidelity_for(&Certificate.endpoint),

					Fidelity::Unverified
				);
			}
		}
	}

	#[cfg(feature = "ReactorBackend")]
	{
		for (Family, Suite) in [
			("DomainCommands", &DomainCommands_Suite),

			("Providers", &Providers_Suite),

			("RPC", &RPC_Suite),
		] {
			assert!(
				Suite.certifies(),

				"{Family} must certify under ReactorBackend"
			);

			assert!(
				Suite.len() >= 8,

				"{Family} has only {} behavioural checks",

				Suite.len()
			);

			let Endpoints:BBTreeSet<&str> = Suite
				.checks()
				.iter()
				.map(|Check| Check.endpoint.as_str())
				.collect();

			assert!(
				Endpoints.len() >= 3,

				"{Family} covers only {} endpoints",

				Endpoints.len()
			);

			for Endpoint in &Endpoints {
				assert!(
					Endpoint.starts_with(&format!("{Family}::")),

					"{Family} endpoint {Endpoint} is not namespaced by family"
				);
			}
		}
	}

	// Structural routing certificates never become Exact at family level and
	// never grant Exact on their own.
	assert!(Routing_Certificates.iter().all(|Certificate| {
		Certificate.oracle == OracleKind::Structural
			&& !Certificate.is_exact()

			&& Certificate.fidelity() == Fidelity::Unverified
	}));

	#[cfg(feature = "ReactorCommands")]
	{
		let Descriptors = crate::IPC::CommandDescriptor::All::File::Fn();

		let Wires:BBTreeSet<&'static str> =
			Descriptors.iter().map(|Descriptor| Descriptor.wire).collect();

		assert_eq!(Wires.len(), Descriptors.len());

		assert!(Wires.len() >= 6);

		assert_eq!(FileSystem_Certificates.len(), Wires.len());

		for Certificate in &FileSystem_Certificates {
			assert_eq!(Certificate.family, "FileSystem");

			assert_eq!(Certificate.oracle, OracleKind::Behavioural);

			assert!(
				Wires.contains(Certificate.endpoint.as_str()),

				"unexpected behavioural certificate endpoint {}",

				Certificate.endpoint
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
				First.fidelity_for(&Certificate.endpoint),

				Fidelity::Exact
			);

			assert_eq!(
				First.fidelity_for(Certificate.endpoint.as_str()),

				Fidelity::Exact
			);
		}

		// Every descriptor wire has both a behavioural FileSystem certificate
		// and a structural Routing certificate; only the behavioural one is
		// exact at family level, while the endpoint as a whole is Exact.
		for Wire in &Wires {
			let Behavioural = Certificates
				.iter()
				.find(|Certificate| {
					Certificate.endpoint == *Wire
						&& Certificate.family == "FileSystem"
				})
				.expect("descriptor behavioural certificate");

			assert!(Behavioural.is_exact());

			assert_eq!(Behavioural.fidelity(), Fidelity::Exact);

			let Routing_Certificate = Certificates
				.iter()
				.find(|Certificate| {
					Certificate.endpoint == *Wire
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
	}

	#[cfg(not(feature = "ReactorCommands"))]
	{
		assert!(FileSystem_Certificates.is_empty());
	}

	// State certificates are behavioural and either fully exact or explicitly
	// unsupported when the reactor feature is not compiled.
	for Certificate in &State_Certificates {
		assert_eq!(Certificate.oracle, OracleKind::Behavioural);

		assert_eq!(Certificate.failed, 0);

		assert_eq!(Certificate.gaps, 0);

		let Suite = First
			.suite(&Certificate.suite)
			.expect("state suite named on certificate");

		assert!(Suite.is_behavioural());

		if Suite.certifies() {
			assert!(Certificate.is_exact());

			assert_eq!(Certificate.fidelity(), Fidelity::Exact);

			assert_eq!(Certificate.passed, Certificate.checks);

			assert_eq!(
				First.fidelity_for(&Certificate.endpoint),

				Fidelity::Exact
			);
		} else {
			assert_eq!(Certificate.unsupported, Certificate.checks);

			assert!(!Certificate.is_exact());

			assert_eq!(Certificate.fidelity(), Fidelity::Unverified);

			assert_eq!(
				First.fidelity_for(&Certificate.endpoint),

				Fidelity::Unverified
			);
		}
	}

	// Exact endpoints are exactly the endpoints of certifying behavioural suites.
	let Exact = crate::IPC::ReactorConformance::Report::ExactEndpoints::Fn();

	assert_eq!(Exact, Expected);

	// Generated non-behavioural endpoints never become Exact from routing
	// structural checks.
	#[cfg(feature = "ReactorParity")]
	{
		use crate::IPC::ReactorParity::Catalog::Catalog;

		let Catalog = Catalog::Current();

		let Behavioural_Endpoints:BBTreeSet<String> =
			Expected.iter().cloned().collect();

		let mut Checked = 0usize;

		for Entry in Catalog.entries() {
			if Behavioural_Endpoints.contains(Entry.endpoint) {
				continue;
			}

			Checked += 1;

			assert_eq!(
				First.fidelity_for(Entry.endpoint),

				Fidelity::Unverified,

				"non-behavioural endpoint {} must stay Unverified",

				Entry.endpoint
			);

			let Endpoint_Certificates:Vec<_> = Certificates
				.iter()
				.filter(|Certificate| {
					Certificate.endpoint.eq_ignore_ascii_case(Entry.endpoint)
				})
				.collect();

			assert!(
				!Endpoint_Certificates.is_empty(),

				"catalog endpoint {} has no routing certificate",

				Entry.endpoint
			);

			for Certificate in Endpoint_Certificates {
				assert_eq!(
					Certificate.oracle,

					OracleKind::Structural,

					"{} must only have structural coverage",

					Entry.endpoint
				);

				assert!(!Certificate.is_exact());

				assert_eq!(Certificate.fidelity(), Fidelity::Unverified);
			}
		}

		assert!(
			Checked > 0,

			"catalog has no non-behavioural endpoints to check"
		);

		#[cfg(feature = "Surface_Generated")]
		{
			let mut RPC_Checked = 0usize;

			for Method in crate::Generated::RPC::METHODS {
				if Behavioural_Endpoints.contains(Method.Surface) {
					continue;
				}

				RPC_Checked += 1;

				assert_eq!(
					First.fidelity_for(Method.Surface),

					Fidelity::Unverified,

					"generated RPC method endpoint {} must stay Unverified",

					Method.Surface
				);
			}

			for Handler in crate::Generated::RPC::HANDLERS {
				if Behavioural_Endpoints.contains(Handler.Surface) {
					continue;
				}

				RPC_Checked += 1;

				assert_eq!(
					First.fidelity_for(Handler.Surface),

					Fidelity::Unverified,

					"generated RPC handler endpoint {} must stay Unverified",

					Handler.Surface
				);
			}

			for Dispatch in crate::Generated::RPC::DISPATCH {
				if Behavioural_Endpoints.contains(Dispatch.Surface) {
					continue;
				}

				RPC_Checked += 1;

				assert_eq!(
					First.fidelity_for(Dispatch.Surface),

					Fidelity::Unverified,

					"generated RPC dispatch endpoint {} must stay Unverified",

					Dispatch.Surface
				);
			}

			assert!(RPC_Checked > 0, "no generated RPC endpoints were checked");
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

	// An empty report certifies nothing.
	let Empty = Report::default();

	assert!(!Empty.is_exact());

	assert_eq!(Empty.fidelity(), Fidelity::Unverified);

	assert_eq!(Empty.fidelity_for("file:readFile"), Fidelity::Unverified);

	assert!(Empty.certificates().is_empty());
}

use bbtree::unsync::BBTreeSet;
