//! # LibraryMountain::IPC::ReactorConformance::Test::CertificatesExport: deterministic certificate manifest export

use std::collections::BTreeSet;

use Reactor::{
	Conformance::{Certificate, OracleKind, Report},
	Routing::Fidelity,
};

#[test]
fn Fn() {
	let Current_Report = crate::IPC::ReactorConformance::Report::Current();

	let Current_Certificates:Vec<Certificate> = Current_Report.certificates();

	let Expected_Exact:Vec<String> =
		crate::IPC::ReactorConformance::Report::ExactSurfaces::Fn();

	let Json = crate::IPC::ReactorConformance::Report::Export::Json();

	// Deterministic: repeated calls and fresh reports render identical bytes.
	assert_eq!(Json, crate::IPC::ReactorConformance::Report::Export::Json());

	let Fresh_First = crate::IPC::ReactorConformance::Report::Fn();

	let Fresh_Second = crate::IPC::ReactorConformance::Report::Fn();

	assert_eq!(
		crate::IPC::ReactorConformance::Report::Export::Of(&Fresh_First),
		crate::IPC::ReactorConformance::Report::Export::Of(&Fresh_Second),
		"equal reports must render byte-identical manifests"
	);

	assert_eq!(
		Json,
		crate::IPC::ReactorConformance::Report::Export::Of(Current_Report),
		"Json must equal the pure export of the current report"
	);

	assert!(Json.ends_with('\n'));

	let Manifest:serde_json::Value =
		serde_json::from_str(&Json).expect("valid export JSON");

	assert_eq!(Manifest["schemaVersion"], serde_json::json!(1));

	assert_eq!(
		Manifest["generator"],
		serde_json::json!("Mountain::IPC::ReactorConformance::Report::Export")
	);

	let Report_Node = &Manifest["report"];

	assert_eq!(
		Report_Node["exact"],
		serde_json::json!(Current_Report.is_exact())
	);

	assert_eq!(
		Report_Node["fidelity"],
		serde_json::json!(Current_Report.fidelity().as_str())
	);

	assert_eq!(
		Report_Node["suites"],
		serde_json::json!(Current_Report.suites().len())
	);

	assert_eq!(
		Report_Node["checks"],
		serde_json::json!(Current_Report.total_checks())
	);

	assert_eq!(
		Report_Node["passed"],
		serde_json::json!(Current_Report.passed())
	);

	assert_eq!(
		Report_Node["failed"],
		serde_json::json!(Current_Report.failed())
	);

	assert_eq!(
		Report_Node["unsupported"],
		serde_json::json!(Current_Report.unsupported())
	);

	assert_eq!(Report_Node["gaps"], serde_json::json!(Current_Report.gaps()));

	let Entries =
		Manifest["certificates"].as_array().expect("certificates array");

	// The manifest carries exactly the actual certificates, no more and no
	// fewer, in the same sorted order.
	assert_eq!(Entries.len(), Current_Certificates.len());

	assert!(!Entries.is_empty());

	let mut Pairs:Vec<(String, String)> = Vec::new();

	let mut Exact_Certificates = 0usize;

	for (Entry, Certificate) in Entries.iter().zip(Current_Certificates.iter())
	{
		assert_eq!(
			Entry["surface"],
			serde_json::json!(Certificate.surface.as_str())
		);

		assert_eq!(
			Entry["family"],
			serde_json::json!(Certificate.family.as_str())
		);

		assert_eq!(
			Entry["suite"],
			serde_json::json!(Certificate.suite.as_str())
		);

		assert_eq!(
			Entry["oracle"],
			serde_json::json!(Certificate.oracle.as_str())
		);

		assert_eq!(
			Entry["fidelity"],
			serde_json::json!(Certificate.fidelity().as_str())
		);

		assert_eq!(Entry["exact"], serde_json::json!(Certificate.is_exact()));

		assert_eq!(Entry["checks"], serde_json::json!(Certificate.checks));

		assert_eq!(Entry["passed"], serde_json::json!(Certificate.passed));

		assert_eq!(Entry["failed"], serde_json::json!(Certificate.failed));

		assert_eq!(
			Entry["unsupported"],
			serde_json::json!(Certificate.unsupported)
		);

		assert_eq!(Entry["gaps"], serde_json::json!(Certificate.gaps));

		if Certificate.is_exact() {
			Exact_Certificates += 1;
		}

		Pairs.push((Certificate.surface.clone(), Certificate.family.clone()));
	}

	let mut Sorted_Pairs = Pairs.clone();

	Sorted_Pairs.sort();

	assert_eq!(
		Pairs, Sorted_Pairs,
		"certificates must be sorted by surface then family"
	);

	// Exact surfaces are exactly the actual Exact surfaces, sorted unique.
	let Exact_Surfaces:Vec<String> = Manifest["exactSurfaces"]
		.as_array()
		.expect("exactSurfaces array")
		.iter()
		.map(|Value| Value.as_str().expect("surface string").to_string())
		.collect();

	assert_eq!(Exact_Surfaces, Expected_Exact);

	let Unique_Surfaces:BTreeSet<&String> = Exact_Surfaces.iter().collect();

	assert_eq!(
		Unique_Surfaces.len(),
		Exact_Surfaces.len(),
		"exactSurfaces must be unique"
	);

	let mut Sorted_Surfaces = Exact_Surfaces.clone();

	Sorted_Surfaces.sort();

	assert_eq!(Exact_Surfaces, Sorted_Surfaces, "exactSurfaces must be sorted");

	// Families are the sorted unique families of the actual certificates.
	let Families:Vec<String> = Manifest["families"]
		.as_array()
		.expect("families array")
		.iter()
		.map(|Value| Value.as_str().expect("family string").to_string())
		.collect();

	let Expected_Families:Vec<String> = Pairs
		.iter()
		.map(|(_, Family)| Family.clone())
		.collect::<BTreeSet<_>>()
		.into_iter()
		.collect();

	assert_eq!(Families, Expected_Families);

	// The extension-state, provider, RPC and wave-6 families are present in
	// the exported manifest whenever the full backend is compiled.
	#[cfg(feature = "ReactorBackend")]
	{
		for Required in [
			"ScannedExtensions",
			"ProviderRegistration",
			"Providers",
			"Rpc",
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
				Expected_Families
					.iter()
					.any(|Family| Family.as_str() == Required),
				"expected certificate families must include {Required}"
			);

			assert!(
				Exact_Surfaces.iter().any(|Surface| {
					Surface.starts_with(&format!("{Required}::"))
				}),
				"expected exact surfaces must include {Required}"
			);
		}
	}

	// Counts are derived from the exported arrays and actual certificates.
	let Counts = &Manifest["counts"];

	assert_eq!(
		Counts["certificates"],
		serde_json::json!(Current_Certificates.len())
	);

	assert_eq!(
		Counts["exactCertificates"],
		serde_json::json!(Exact_Certificates)
	);

	assert_eq!(
		Counts["exactSurfaces"],
		serde_json::json!(Expected_Exact.len())
	);

	assert_eq!(Counts["families"], serde_json::json!(Expected_Families.len()));

	// Every exact surface has at least one exact behavioural certificate.
	for Surface in &Exact_Surfaces {
		let Matching:Vec<&Certificate> = Current_Certificates
			.iter()
			.filter(|Certificate| Certificate.surface == *Surface)
			.collect();

		assert!(
			!Matching.is_empty(),
			"exact surface {Surface} has no certificate"
		);

		assert!(
			Matching.iter().any(|Certificate| {
				Certificate.is_exact()
					&& Certificate.oracle == OracleKind::Behavioural
					&& Certificate.fidelity() == Fidelity::Exact
			}),
			"exact surface {Surface} must have an exact behavioural certificate"
		);
	}

	// Only behavioural, fully passing certificates are exported as exact, and
	// every exact certificate's surface is listed in exactSurfaces.
	for Certificate in &Current_Certificates {
		if Certificate.is_exact() {
			assert_eq!(Certificate.oracle, OracleKind::Behavioural);

			assert_eq!(Certificate.fidelity(), Fidelity::Exact);

			assert!(Exact_Surfaces.contains(&Certificate.surface));
		}
	}

	// Structural certificates are never exported as exact; a surface that also
	// has an exact behavioural certificate (for example a descriptor wire) may
	// still be listed in exactSurfaces because of that behavioural evidence.
	for Certificate in Current_Certificates
		.iter()
		.filter(|Certificate| Certificate.oracle == OracleKind::Structural)
	{
		assert!(!Certificate.is_exact());

		assert_eq!(Certificate.fidelity(), Fidelity::Unverified);

		let Entry = Entries
			.iter()
			.find(|Entry| {
				Entry["surface"]
					== serde_json::json!(Certificate.surface.as_str())
					&& Entry["family"]
						== serde_json::json!(Certificate.family.as_str())
			})
			.expect("structural certificate entry");

		assert_eq!(Entry["exact"], serde_json::json!(false));

		assert_eq!(Entry["fidelity"], serde_json::json!("Unverified"));
	}

	// Pure export of an empty report certifies nothing.
	let Empty = Report::default();

	let Empty_Json = crate::IPC::ReactorConformance::Report::Export::Of(&Empty);

	let Empty_Manifest:serde_json::Value =
		serde_json::from_str(&Empty_Json).expect("valid empty export");

	assert_eq!(
		Empty_Manifest["certificates"].as_array().map(Vec::len),
		Some(0)
	);

	assert_eq!(
		Empty_Manifest["exactSurfaces"].as_array().map(Vec::len),
		Some(0)
	);

	assert_eq!(Empty_Manifest["report"]["exact"], serde_json::json!(false));

	assert_eq!(
		Empty_Manifest["report"]["fidelity"],
		serde_json::json!("Unverified")
	);

	// Writing to a temporary directory persists exactly the exported bytes.
	let Dir = crate::IPC::ReactorConformance::Runtime::TempDir::Fn(
		"certificates-export",
	);

	let Target = Dir.join("nested").join("Certificates.json");

	crate::IPC::ReactorConformance::Report::Export::Write(&Target)
		.expect("write manifest to temp directory");

	let Written =
		std::fs::read_to_string(&Target).expect("read written manifest");

	assert_eq!(Written, Json);

	assert_eq!(
		std::fs::read(&Target).expect("read manifest bytes"),
		Json.as_bytes()
	);

	// The env-gated helper writes only when LAND_CONFORMANCE_WRITE=1.
	match std::env::var(
		crate::IPC::ReactorConformance::Report::Export::Write_Environment,
	)
	.ok()
	.as_deref()
	{
		Some("1") => {
			let Requested =
				crate::IPC::ReactorConformance::Report::Export::Write_Requested()
					.expect("requested committed manifest");

			assert_eq!(
				Requested,
				crate::IPC::ReactorConformance::Report::Export::Artifact()
			);

			let Committed = std::fs::read_to_string(&Requested)
				.expect("read refreshed committed manifest");

			assert_eq!(Committed, Json);
		},

		_ => {
			assert_eq!(
				crate::IPC::ReactorConformance::Report::Export::Write_Requested(
				),
				None
			);
		},
	}

	// When committed, the generated artifact matches the current report in the
	// full backend configuration used to refresh it.
	#[cfg(all(feature = "ReactorBackend", feature = "Water_Generated"))]
	{
		let Artifact =
			crate::IPC::ReactorConformance::Report::Export::Artifact();

		let Committed =
			std::fs::read_to_string(&Artifact).unwrap_or_else(|Error| {
				panic!(
					"missing committed certificate manifest {}: {Error}; run the \
					 conformance tests with LAND_CONFORMANCE_WRITE=1",
					Artifact.display()
				)
			});

		assert_eq!(
			Committed, Json,
			"committed certificate manifest is stale; refresh it with \
			 LAND_CONFORMANCE_WRITE=1"
		);
	}
}
