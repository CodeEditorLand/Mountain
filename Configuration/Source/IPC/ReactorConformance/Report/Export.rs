//! # LibraryMountain::IPC::ReactorConformance::Report::Export: deterministic certificate row export
//!
//! ## Contract
//!
//! - `Rows(Report)` builds deterministic typed
//!   `Store::Derived::Kind::ReactorConformanceCertificate` rows from
//!   `Report.certificates()` and the exact endpoints derived from that report.
//!   `Report::certificates()` already yields one canonical group per ASCII
//!   case-insensitive `(endpoint, family)` pair, with every spelling's checks
//!   summed into the group; certificates are sorted by `(endpoint, family)`;
//!   exact endpoints and families are sorted unique; equal reports therefore
//!   build identical rows.
//! - `Rows(Report)` emits one `Report` summary row carrying `SchemaVersion`,
//!   `Generator`, the report totals (`Checks`, `Exact`, `Failed`, `Fidelity`,
//!   `Gaps`, `Passed`, `Suites`, `Unsupported`), the recorded counts
//!   (`CertificateCount`, `ExactCertificateCount`, `ExactEndpointCount`,
//!   `FamilyCount`), the sorted unique `ExactEndpoints` and `Families` lists,
//!   and one row per canonical `(endpoint, family)` certificate keyed
//!   `Certificate/<Endpoint>\u{1f}<Family>` with `Endpoint`, `Family`, `Suite`,
//!   `Oracle`, `Fidelity`, `Exact`, `Checks`, `Passed`, `Failed`, `Unsupported`
//!   and `Gaps`.
//! - `Exact_Endpoints(Report)` returns the sorted unique endpoints whose
//!   fidelity in `Report` is `Exact`.
//! - `Write(Target)` publishes `Rows(Report::Current())` into the redb store at
//!   `Target`, creating parent directories, and returns the published row
//!   count.
//! - `Store_Path()` is the build-local `Target/Knowledge.redb` under the Land
//!   root; `Write_Requested()` publishes there only when the environment
//!   variable `LAND_CONFORMANCE_WRITE` equals `"1"`; otherwise it writes
//!   nothing and returns `None`.
//!
//! ## Refreshing the typed rows
//!
//! Run the conformance tests in the full backend configuration with the
//! environment variable set:
//!
//! ```text
//! LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib \
//!   --features ReactorBackend ReactorConformance -- IPC::ReactorConformance
//! ```
//!
//! The export test publishes the rows into `Target/Knowledge.redb` and then
//! verifies that the stored rows equal the current export. No certificate list
//! is maintained by hand and no JSON manifest is written.
//!
//! ## Canonical provenance
//!
//! The typed rows are the recorded evidence of a compiled report; they are not
//! a `Land.Certificate/1` envelope. The Maintain domain `Maintain.Conformance`
//! (`Element/Maintain/Configuration/Source/Derivation/Conformance.rs`) reads
//! the rows and its conformance sources, validates the recorded shape, counts
//! and exactness semantics, and emits the canonical
//! `Certificates.certificate.json` certificate in the same `Generated/`
//! directory. That certificate records
//! `Metadata.BehaviouralSuitesExecuted = false` and
//! `Metadata.Evidence = "RecordedManifestOnly"`: it attests the recorded rows
//! and verdicts without running or re-certifying any suite.
//!
//! After refreshing the rows with the gated test command above, re-emit the
//! canonical certificate and the provenance manifest:
//!
//! ```text
//! cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance
//! cargo run -q -p Maintain -- Provenance
//! ```
//!
//! `Maintain Derivations Check` and `Maintain Gate` (`ConformanceGate`)
//! report the certificate as stale when the rows or any covered conformance
//! source changes; the certificate is never refreshed by hand.
//!
//! ## Limits
//!
//! - The rows are evidence of the compiled report, not an independent oracle:
//!   they cannot certify anything the suites did not already earn.
//! - The canonical certificate beside the rows attests recorded evidence only;
//!   refreshing the rows still requires running the suites in the full backend
//!   configuration with `LAND_CONFORMANCE_WRITE=1`.
//! - `Rows()` and `Write_Requested()` snapshot `Report::Current()` for the
//!   compiled feature set. Rows refreshed in one feature configuration (for
//!   example `ReactorBackend` with default features) do not match a report
//!   compiled with different features; the export test only enforces equality
//!   in the full backend configuration.
//! - The rows live in build-local `Target/Knowledge.redb`; a fresh checkout has
//!   no rows until the gated export test runs.

/// Environment variable that enables publishing the build-local rows.
pub const Write_Environment: &str = "LAND_CONFORMANCE_WRITE";

/// Manifest schema version recorded in the summary row.
pub const Schema_Version: u32 = 2;

/// Stable producer name recorded in the summary row and row provenance.
pub const Generator: &str = "Mountain::IPC::ReactorConformance::Report::Export";

/// Key of the report-level summary row; must match
/// `Maintain::Derivation::Conformance::Summary_Key`.
pub const Summary_Key: &str = "Report";

/// Key prefix of one certificate row.
pub const Certificate_Prefix: &str = "Certificate/";

/// Sorted unique endpoints whose fidelity in `Report` is `Exact`.
pub fn Exact_Endpoints(Report: &Conformance_Report) -> Vec<String> {
	Report
		.certificates()
		.into_iter()
		.filter(|Certificate| {
			Report.fidelity_for(&Certificate.endpoint) == Fidelity::Exact
		})
		.map(|Certificate| Certificate.endpoint)
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect()
}

/// Builds deterministic typed certificate rows for `Report`.
pub fn Rows(
	Report: &Conformance_Report,
) -> Vec<Store::Derived::Row::DerivedRowType> {
	let mut Certificates = Report.certificates();

	Certificates.sort_by(|Left, Right| {
		Left.endpoint
			.cmp(&Right.endpoint)
			.then_with(|| Left.family.cmp(&Right.family))
	});

	let Exact = Exact_Endpoints(Report);

	let Families: Vec<String> = Certificates
		.iter()
		.map(|Certificate| Certificate.family.clone())
		.collect::<BBTreeSet<_>>()
		.into_iter()
		.collect();

	let Exact_Certificates = Certificates
		.iter()
		.filter(|Certificate| Certificate.is_exact())
		.count();

	let Row =
		|Key: String, Values: Vec<Store::Derived::Column::DerivedColumn>| {
			Store::Derived::Row::DerivedRowType {
			Kind:Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate,

			Key,

			Values,

			Provenance:String::from(Generator),

			Source_Digest:String::new(),
		}
		};

	let mut Rows: Vec<Store::Derived::Row::DerivedRowType> =
		Vec::with_capacity(Certificates.len() + 1);

	for Certificate in &Certificates {
		Rows.push(Row(
			format!(
				"{Certificate_Prefix}{}\u{1f}{}",
				Certificate.endpoint, Certificate.family
			),
			vec![
				Text("Family", &Certificate.family),
				Text("Fidelity", Certificate.fidelity().as_str()),
				Text("Oracle", Certificate.oracle.as_str()),
				Text("Suite", &Certificate.suite),
				Text("Endpoint", &Certificate.endpoint),
				Flag("Exact", Certificate.is_exact()),
				Unsigned("Checks", Certificate.checks),
				Unsigned("Passed", Certificate.passed),
				Unsigned("Failed", Certificate.failed),
				Unsigned("Unsupported", Certificate.unsupported),
				Unsigned("Gaps", Certificate.gaps),
			],
		));
	}

	Rows.push(Row(
		String::from(Summary_Key),
		vec![
			Unsigned("CertificateCount", Certificates.len()),
			Unsigned("Checks", Report.total_checks()),
			Flag("Exact", Report.is_exact()),
			Unsigned("ExactCertificateCount", Exact_Certificates),
			Unsigned("ExactEndpointCount", Exact.len()),
			List("ExactEndpoints", Exact),
			Unsigned("Failed", Report.failed()),
			List("Families", Families.clone()),
			Unsigned("FamilyCount", Families.len()),
			Text("Fidelity", Report.fidelity().as_str()),
			Unsigned("Gaps", Report.gaps()),
			Text("Generator", Generator),
			Unsigned("Passed", Report.passed()),
			Unsigned("SchemaVersion", Schema_Version as usize),
			Unsigned("Suites", Report.suites().len()),
			Unsigned("Unsupported", Report.unsupported()),
		],
	));

	Rows
}

/// Publishes the current rows into the store at `Target`, creating parent
/// directories.
pub fn Write(Target: &FSPath) -> Result<usize, String> {
	if let Some(Parent) = Target.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"create conformance store directory {}: {Why}",
				Parent.display()
			)
		})?;
	}

	Store::Derived::Publish::Fn(Target, &Rows(super::Current()))
}

/// Build-local `Target/Knowledge.redb` under the Land root.
pub fn Store_Path() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.join(Common::Profile::Layout::Build::StoreFile::Const)
}

/// Publishes the current rows to the build-local store only when
/// `LAND_CONFORMANCE_WRITE=1`.
pub fn Write_Requested() -> Option<PathBuf> {
	if Hosted::Environment::Read::String(Write_Environment).as_deref()
		!= Some("1")
	{
		return None;
	}

	let Target = Store_Path();

	Write(&Target).expect("publish ReactorConformance certificate rows");

	Some(Target)
}

fn Column(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}

fn Text(Name: &str, Value: &str) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	)
}

fn Unsigned(Name: &str, Value: usize) -> Store::Derived::Column::DerivedColumn {
	Column(
		Name,
		Store::Derived::Value::DerivedValueEnum::Unsigned(Value as u64),
	)
}

fn Flag(Name: &str, Value: bool) -> Store::Derived::Column::DerivedColumn {
	Column(Name, Store::Derived::Value::DerivedValueEnum::Flag(Value))
}

fn List(
	Name: &str,

	Values: Vec<String>,
) -> Store::Derived::Column::DerivedColumn {
	Column(Name, Store::Derived::Value::DerivedValueEnum::TextList(Values))
}

use std::path::{Path as FSPath, PathBuf};

use Reactor::{Conformance::Report as Conformance_Report, Routing::Fidelity};
use bbtree::unsync::BBTreeSet;
