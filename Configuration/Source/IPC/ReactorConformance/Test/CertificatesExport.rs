//! # LibraryMountain::IPC::ReactorConformance::Test::CertificatesExport: deterministic certificate row export

#[test]
fn Fn() {
	let Current_Report = crate::IPC::ReactorConformance::Report::Current();

	let Current_Certificates: Vec<Certificate> = Current_Report.certificates();

	let Expected_Exact: Vec<String> =
		crate::IPC::ReactorConformance::Report::ExactEndpoints::Fn();

	let Rows =
		crate::IPC::ReactorConformance::Report::Export::Rows(Current_Report);

	// Deterministic: repeated calls and fresh reports build identical rows.
	assert_eq!(
		Rows,
		crate::IPC::ReactorConformance::Report::Export::Rows(Current_Report)
	);

	assert_eq!(
		crate::IPC::ReactorConformance::Report::Export::Rows(
			&crate::IPC::ReactorConformance::Report::Fn()
		),
		crate::IPC::ReactorConformance::Report::Export::Rows(
			&crate::IPC::ReactorConformance::Report::Fn()
		),
		"equal reports must build identical rows"
	);

	for Row in &Rows {
		assert_eq!(
			Row.Kind,

			Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate
		);

		assert_eq!(
			Row.Provenance,
			crate::IPC::ReactorConformance::Report::Export::Generator
		);

		assert!(Row.Source_Digest.is_empty());
	}

	let Summary = Rows
		.iter()
		.find(|Row| {
			Row.Key
				== crate::IPC::ReactorConformance::Report::Export::Summary_Key
		})
		.expect("report summary row");

	let Certificate_Rows: Vec<&Store::Derived::Row::DerivedRowType> = Rows
		.iter()
		.filter(|Row| {
			Row.Key
				!= crate::IPC::ReactorConformance::Report::Export::Summary_Key
		})
		.collect();

	assert_eq!(Rows.len(), Current_Certificates.len() + 1);

	assert_eq!(Certificate_Rows.len(), Current_Certificates.len());

	assert!(!Certificate_Rows.is_empty());

	assert_eq!(Unsigned_Column(Summary, "SchemaVersion"), 2);

	assert_eq!(
		Text_Column(Summary, "Generator"),
		"Mountain::IPC::ReactorConformance::Report::Export"
	);

	assert_eq!(
		Unsigned_Column(Summary, "Checks"),
		Current_Report.total_checks() as u64
	);

	assert_eq!(Flag_Column(Summary, "Exact"), Current_Report.is_exact());

	assert_eq!(
		Unsigned_Column(Summary, "Failed"),
		Current_Report.failed() as u64
	);

	assert_eq!(
		Text_Column(Summary, "Fidelity"),
		Current_Report.fidelity().as_str()
	);

	assert_eq!(Unsigned_Column(Summary, "Gaps"), Current_Report.gaps() as u64);

	assert_eq!(
		Unsigned_Column(Summary, "Passed"),
		Current_Report.passed() as u64
	);

	assert_eq!(
		Unsigned_Column(Summary, "Suites"),
		Current_Report.suites().len() as u64
	);

	assert_eq!(
		Unsigned_Column(Summary, "Unsupported"),
		Current_Report.unsupported() as u64
	);

	let mut Sorted_Certificates = Current_Certificates.clone();

	Sorted_Certificates.sort_by(|Left, Right| {
		Left.endpoint
			.cmp(&Right.endpoint)
			.then_with(|| Left.family.cmp(&Right.family))
	});

	let mut Pairs: Vec<(String, String)> = Vec::new();

	let mut Exact_Certificates = 0usize;

	for (Row, Certificate) in
		Certificate_Rows.iter().zip(Sorted_Certificates.iter())
	{
		assert_eq!(Text_Column(Row, "Endpoint"), Certificate.endpoint);

		assert_eq!(Text_Column(Row, "Family"), Certificate.family);

		assert_eq!(Text_Column(Row, "Suite"), Certificate.suite);

		assert_eq!(Text_Column(Row, "Oracle"), Certificate.oracle.as_str());

		assert_eq!(
			Text_Column(Row, "Fidelity"),
			Certificate.fidelity().as_str()
		);

		assert_eq!(Flag_Column(Row, "Exact"), Certificate.is_exact());

		assert_eq!(Unsigned_Column(Row, "Checks"), Certificate.checks as u64);

		assert_eq!(Unsigned_Column(Row, "Passed"), Certificate.passed as u64);

		assert_eq!(Unsigned_Column(Row, "Failed"), Certificate.failed as u64);

		assert_eq!(
			Unsigned_Column(Row, "Unsupported"),
			Certificate.unsupported as u64
		);

		assert_eq!(Unsigned_Column(Row, "Gaps"), Certificate.gaps as u64);

		if Certificate.is_exact() {
			Exact_Certificates += 1;
		}

		Pairs.push((Certificate.endpoint.clone(), Certificate.family.clone()));
	}

	let mut Sorted_Pairs = Pairs.clone();

	Sorted_Pairs.sort();

	assert_eq!(
		Pairs, Sorted_Pairs,
		"certificates must be sorted by endpoint then family"
	);

	// One canonical group per (endpoint, family), ASCII case-insensitive: no
	// two certificate rows may differ only in endpoint or family letter case.
	let Folded_Pairs: BBTreeSet<(String, String)> = Pairs
		.iter()
		.map(|(Endpoint, Family)| {
			(Endpoint.to_ascii_lowercase(), Family.to_ascii_lowercase())
		})
		.collect();

	assert_eq!(
		Folded_Pairs.len(),
		Pairs.len(),
		"certificates must have one canonical group per ASCII case-insensitive (endpoint, family)"
	);

	// Exact endpoints are exactly the actual Exact endpoints, sorted unique.
	let Exact_Endpoints: Vec<String> = List_Column(Summary, "ExactEndpoints");

	assert_eq!(Exact_Endpoints, Expected_Exact);

	let Unique_Endpoints: BBTreeSet<&String> = Exact_Endpoints.iter().collect();

	assert_eq!(
		Unique_Endpoints.len(),
		Exact_Endpoints.len(),
		"exactEndpoints must be unique"
	);

	let mut Sorted_Endpoints = Exact_Endpoints.clone();

	Sorted_Endpoints.sort();

	assert_eq!(
		Exact_Endpoints, Sorted_Endpoints,
		"exactEndpoints must be sorted"
	);

	// Families are the sorted unique families of the actual certificates.
	let Families: Vec<String> = List_Column(Summary, "Families");

	let Expected_Families: Vec<String> = Pairs
		.iter()
		.map(|(_, Family)| Family.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect();

	assert_eq!(Families, Expected_Families);

	// The extension-state, provider, RPC and wave-6 families are present in
	// the exported rows whenever the full backend is compiled.
	#[cfg(feature = "ReactorBackend")]
	{
		for Required in [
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
				Expected_Families
					.iter()
					.any(|Family| Family.as_str() == Required),
				"expected certificate families must include {Required}"
			);

			assert!(
				Exact_Endpoints.iter().any(|Endpoint| {
					Endpoint.starts_with(&format!("{Required}::"))
				}),
				"expected exact endpoints must include {Required}"
			);
		}
	}

	// Counts are derived from the exported rows and actual certificates.
	assert_eq!(
		Unsigned_Column(Summary, "CertificateCount"),
		Current_Certificates.len() as u64
	);

	assert_eq!(
		Unsigned_Column(Summary, "ExactCertificateCount"),
		Exact_Certificates as u64
	);

	assert_eq!(
		Unsigned_Column(Summary, "ExactEndpointCount"),
		Expected_Exact.len() as u64
	);

	assert_eq!(
		Unsigned_Column(Summary, "FamilyCount"),
		Expected_Families.len() as u64
	);

	// Every exact endpoint has at least one exact behavioural certificate.
	for Endpoint in &Exact_Endpoints {
		let Matching: Vec<&Certificate> = Current_Certificates
			.iter()
			.filter(|Certificate| Certificate.endpoint == *Endpoint)
			.collect();

		assert!(
			!Matching.is_empty(),
			"exact endpoint {Endpoint} has no certificate"
		);

		assert!(
			Matching.iter().any(|Certificate| {
				Certificate.is_exact()
					&& Certificate.oracle == OracleKind::Behavioural
					&& Certificate.fidelity() == Fidelity::Exact
			}),
			"exact endpoint {Endpoint} must have an exact behavioural certificate"
		);
	}

	// Only behavioural, fully passing certificates are exported as exact, and
	// every exact certificate's endpoint is listed in exactEndpoints.
	for Certificate in &Current_Certificates {
		if Certificate.is_exact() {
			assert_eq!(Certificate.oracle, OracleKind::Behavioural);

			assert_eq!(Certificate.fidelity(), Fidelity::Exact);

			assert!(Exact_Endpoints.contains(&Certificate.endpoint));
		}
	}

	// Structural certificates are never exported as exact; an endpoint that
	// also has an exact behavioural certificate (for example a descriptor wire)
	// may still be listed in exactEndpoints because of that behavioural
	// evidence.
	for Certificate in Current_Certificates
		.iter()
		.filter(|Certificate| Certificate.oracle == OracleKind::Structural)
	{
		assert!(!Certificate.is_exact());

		assert_eq!(Certificate.fidelity(), Fidelity::Unverified);

		let Row = Certificate_Rows
			.iter()
			.find(|Row| {
				Text_Column(Row, "Endpoint") == Certificate.endpoint
					&& Text_Column(Row, "Family") == Certificate.family
			})
			.expect("structural certificate row");

		assert_eq!(Flag_Column(Row, "Exact"), false);

		assert_eq!(Text_Column(Row, "Fidelity"), "Unverified");
	}

	// Pure export of an empty report certifies nothing.
	let Empty = Report::default();

	let Empty_Rows =
		crate::IPC::ReactorConformance::Report::Export::Rows(&Empty);

	assert_eq!(Empty_Rows.len(), 1);

	let Empty_Summary = &Empty_Rows[0];

	assert_eq!(
		Empty_Summary.Key,
		crate::IPC::ReactorConformance::Report::Export::Summary_Key
	);

	assert_eq!(Unsigned_Column(Empty_Summary, "CertificateCount"), 0);

	assert_eq!(Unsigned_Column(Empty_Summary, "ExactEndpointCount"), 0);

	assert_eq!(Unsigned_Column(Empty_Summary, "FamilyCount"), 0);

	assert_eq!(Flag_Column(Empty_Summary, "Exact"), false);

	assert_eq!(Text_Column(Empty_Summary, "Fidelity"), "Unverified");

	assert!(List_Column(Empty_Summary, "ExactEndpoints").is_empty());

	assert!(List_Column(Empty_Summary, "Families").is_empty());

	// Publishing to a temporary store persists exactly the exported rows.
	let Dir = crate::IPC::ReactorConformance::Runtime::TempDirectory::Fn(
		"certificates-export",
	);

	let Target = Dir.join("nested").join("Knowledge.redb");

	assert_eq!(
		crate::IPC::ReactorConformance::Report::Export::Write(&Target)
			.expect("publish rows to temp store"),
		Rows.len()
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Target,

			Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate,
		)
		.expect("read published rows"),

		Rows
	);

	// The env-gated helper publishes only when LAND_CONFORMANCE_WRITE=1.
	match std::env::var(
		crate::IPC::ReactorConformance::Report::Export::Write_Environment,
	)
	.ok()
	.as_deref()
	{
		Some("1") => {
			let Requested =
				crate::IPC::ReactorConformance::Report::Export::Write_Requested()
					.expect("requested committed rows");

			assert_eq!(
				Requested,
				crate::IPC::ReactorConformance::Report::Export::Store_Path()
			);

			assert_eq!(
				Store::Derived::Read::Fn(
					&Requested,

					Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate,
				)
				.expect("read refreshed rows"),

				Rows
			);
		},

		_ => {
			assert_eq!(
				crate::IPC::ReactorConformance::Report::Export::Write_Requested(
				),
				None
			);
		},
	}

	// When committed, the stored rows match the current report in the full
	// backend configuration used to refresh them.
	#[cfg(all(feature = "ReactorBackend", feature = "Surface_Generated"))]
	{
		let Store_Path =
			crate::IPC::ReactorConformance::Report::Export::Store_Path();

		assert_eq!(
			Store::Derived::Read::Fn(
				&Store_Path,

				Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate,
			)
			.unwrap_or_else(|Error| {
				panic!(
					"missing committed ReactorConformanceCertificate rows {}: \
				 {Error}; run the conformance tests with LAND_CONFORMANCE_WRITE=1",
					Store_Path.display()
				)
			}),

			Rows,

			"stored conformance rows are stale; refresh them with \
			 LAND_CONFORMANCE_WRITE=1"
		);
	}
}

fn Column<'a>(
	Row: &'a Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> &'a Store::Derived::Value::DerivedValueEnum {
	&Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.unwrap_or_else(|| panic!("row {} has no column {Name}", Row.Key))
		.Value
}

fn Text_Column(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> String {
	match Column(Row, Name) {
		Store::Derived::Value::DerivedValueEnum::Text(Value) => Value.clone(),

		Other => {
			panic!("row {} column {Name} is not Text: {Other:?}", Row.Key)
		},
	}
}

fn Unsigned_Column(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> u64 {
	match Column(Row, Name) {
		Store::Derived::Value::DerivedValueEnum::Unsigned(Value) => *Value,

		Other => {
			panic!("row {} column {Name} is not Unsigned: {Other:?}", Row.Key)
		},
	}
}

fn Flag_Column(Row: &Store::Derived::Row::DerivedRowType, Name: &str) -> bool {
	match Column(Row, Name) {
		Store::Derived::Value::DerivedValueEnum::Flag(Value) => *Value,

		Other => {
			panic!("row {} column {Name} is not Flag: {Other:?}", Row.Key)
		},
	}
}

fn List_Column(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Vec<String> {
	match Column(Row, Name) {
		Store::Derived::Value::DerivedValueEnum::TextList(Value) => {
			Value.clone()
		},

		Other => {
			panic!("row {} column {Name} is not TextList: {Other:?}", Row.Key)
		},
	}
}

use Reactor::{
	Conformance::{Certificate, OracleKind, Report},
	Routing::Fidelity,
};
use bbtree::unsync::BBTreeSet;
