//! # LibraryMountain::IPC::ReactorConformance::Report::Export: deterministic certificate manifest export
//!
//! ## Contract
//!
//! - `Of(Report)` renders a deterministic, pretty-printed JSON manifest from
//!   `Report.certificates()` and the exact surfaces derived from that report.
//!   `Report::certificates()` already yields one canonical group per ASCII
//!   case-insensitive `(surface, family)` pair, with every spelling's checks
//!   summed into the group; certificates are sorted by `(surface, family)`;
//!   exact surfaces and families are sorted unique; equal reports therefore
//!   render byte-identical text.
//! - `JSON()` renders `Of(Report::Current())`.
//! - `Exact_Surfaces(Report)` returns the sorted unique surfaces whose fidelity
//!   in `Report` is `Exact`.
//! - `Write(Target)` writes `JSON()` to `Target`, creating parent directories.
//! - `Artifact()` is the committed manifest path
//!   `Configuration/Source/IPC/ReactorConformance/Generated/Certificates.json`
//!   under the Mountain crate root; `Write_Committed()` writes `JSON()` there.
//! - `Write_Requested()` calls `Write_Committed()` only when the environment
//!   variable `LAND_CONFORMANCE_WRITE` equals `"1"`; otherwise it writes
//!   nothing and returns `None`.
//!
//! ## Manifest shape
//!
//! Schema version `1`:
//!
//! - `schemaVersion`: integer schema version.
//! - `generator`: stable producer name.
//! - `report`: `exact`, `fidelity`, `suites`, `checks`, `passed`, `failed`,
//!   `unsupported` and `gaps` for the whole report.
//! - `counts`: `certificates`, `exactCertificates`, `exactSurfaces` and
//!   `families`, derived from the arrays below and never hand-maintained.
//! - `families`: sorted unique certificate families.
//! - `exactSurfaces`: sorted unique surfaces whose fidelity is `Exact`.
//! - `certificates`: one object per canonical `(surface, family)` certificate
//!   (ASCII case-insensitive identity, canonical spelling = smallest raw
//!   spelling in the group) in ascending `(surface, family)` order with
//!   `surface`, `family`, `suite`, `oracle`, `fidelity`, `exact`, `checks`,
//!   `passed`, `failed`, `unsupported` and `gaps`.
//!
//! ## Refreshing the committed manifest
//!
//! Run the conformance tests in the full backend configuration with the
//! environment variable set:
//!
//! ```text
//! LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib \
//!   --features ReactorBackend ReactorConformance -- IPC::ReactorConformance
//! ```
//!
//! The export test rewrites the committed artifact from `Report::Current()`
//! and then verifies that the committed bytes equal the current export. No
//! certificate list is maintained by hand.
//!
//! ## Canonical provenance
//!
//! The manifest is the recorded evidence of a compiled report; it is not a
//! `Land.Certificate/1` envelope. The Maintain domain `Maintain.Conformance`
//! (`Element/Maintain/Configuration/Source/Derivation/Conformance.rs`) reads
//! this deterministic manifest and its conformance sources, validates the
//! recorded shape, counts and exactness semantics, and emits the canonical
//! `Certificates.certificate.json` certificate in the same `Generated/`
//! directory. That certificate records
//! `Metadata.BehaviouralSuitesExecuted = false` and
//! `Metadata.Evidence = "RecordedManifestOnly"`: it attests the recorded
//! manifest bytes and verdicts without running or re-certifying any suite.
//!
//! After refreshing this manifest with the gated test command above, re-emit
//! the canonical certificate and the provenance manifest:
//!
//! ```text
//! cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance
//! cargo run -q -p Maintain -- Provenance
//! ```
//!
//! `Maintain Derivations Check` and `Maintain Gate` (`ConformanceGate`)
//! report the certificate as stale when the manifest or any covered
//! conformance source changes; the certificate is never refreshed by hand.
//!
//! ## Limits
//!
//! - The manifest is evidence of the compiled report, not an independent
//!   oracle: it cannot certify anything the suites did not already earn.
//! - The canonical certificate beside the manifest attests recorded manifest
//!   bytes only; refreshing the manifest still requires running the suites in
//!   the full backend configuration with `LAND_CONFORMANCE_WRITE=1`.
//! - `JSON()`, `Write_Committed()` and `Write_Requested()` snapshot
//!   `Report::Current()` for the compiled feature set. A manifest refreshed in
//!   one feature configuration (for example `ReactorBackend` with default
//!   features) does not match a report compiled with different features; the
//!   export test only enforces committed equality in the full backend
//!   configuration.
//! - The committed artifact lives under `ReactorConformance/Generated/`, which
//!   rustfmt ignores as generated output; it is a JSON data file, not Rust
//!   source.

use std::{
	collections::BTreeSet,
	path::{Path as FSPath, PathBuf},
};

use Reactor::{Conformance::Report as Conformance_Report, Routing::Fidelity};

use serde_json::json;

/// Environment variable that enables rewriting the committed manifest.
pub const Write_Environment:&str = "LAND_CONFORMANCE_WRITE";

/// Manifest schema version emitted by `Of` and `JSON`.
pub const Schema_Version:u32 = 1;

/// Path of the committed certificate manifest under the crate root.
pub fn Artifact() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source")
		.join("IPC")
		.join("ReactorConformance")
		.join("Generated")
		.join("Certificates.json")
}

/// Sorted unique surfaces whose fidelity in `Report` is `Exact`.
pub fn Exact_Surfaces(Report:&Conformance_Report) -> Vec<String> {

	Report
		.certificates()
		.into_iter()
		.filter(|Certificate| {
			Report.fidelity_for(&Certificate.surface) == Fidelity::Exact
		})
		.map(|Certificate| Certificate.surface)
		.collect::<BTreeSet<_>>()
		.into_iter()
		.collect()
}

/// Renders a deterministic certificate manifest for `Report`.
pub fn Of(Report:&Conformance_Report) -> String {

	let mut Certificates = Report.certificates();

	Certificates.sort_by(|Left, Right| {
		Left.surface
			.cmp(&Right.surface)
			.then_with(|| Left.family.cmp(&Right.family))
	});

	let Exact = Exact_Surfaces(Report);

	let Families:BTreeSet<String> = Certificates
		.iter()
		.map(|Certificate| Certificate.family.clone())
		.collect();

	let Exact_Certificates = Certificates
		.iter()
		.filter(|Certificate| Certificate.is_exact())
		.count();

	let Manifest = json!({
		"certificates": Certificates
			.iter()
			.map(|Certificate| {
				json!({
					"checks": Certificate.checks,

					"exact": Certificate.is_exact(),

					"failed": Certificate.failed,

					"family": Certificate.family.as_str(),

					"fidelity": Certificate.fidelity().as_str(),

					"gaps": Certificate.gaps,

					"oracle": Certificate.oracle.as_str(),

					"passed": Certificate.passed,

					"suite": Certificate.suite.as_str(),

					"surface": Certificate.surface.as_str(),

					"unsupported": Certificate.unsupported,
				})
			})
			.collect::<Vec<_>>(),

		"counts": {
			"certificates": Certificates.len(),

			"exactCertificates": Exact_Certificates,

			"exactSurfaces": Exact.len(),

			"families": Families.len(),
		},

		"exactSurfaces": Exact,

		"families": Families.into_iter().collect::<Vec<_>>(),

		"generator": "Mountain::IPC::ReactorConformance::Report::Export",

		"report": {
			"checks": Report.total_checks(),

			"exact": Report.is_exact(),

			"failed": Report.failed(),

			"fidelity": Report.fidelity().as_str(),

			"gaps": Report.gaps(),

			"passed": Report.passed(),

			"suites": Report.suites().len(),

			"unsupported": Report.unsupported(),
		},

		"schemaVersion": Schema_Version,
	});

	let mut Text = serde_json::to_string_pretty(&Manifest)
		.expect("serialize ReactorConformance certificate manifest");

	Text.push('\n');

	Text
}

/// Renders the manifest for `Report::Current()`.
pub fn JSON() -> String { Of(super::Current()) }

/// Writes the current manifest to `Target`, creating parent directories.
pub fn Write(Target:&FSPath) -> std::io::Result<()> {

	if let Some(Parent) = Target.parent() {
		std::fs::create_dir_all(Parent)?;
	}

	std::fs::write(Target, JSON().as_bytes())
}

/// Writes the current manifest to the committed artifact path.
pub fn Write_Committed() -> std::io::Result<PathBuf> {

	let Target = Artifact();

	Write(&Target)?;

	Ok(Target)
}

/// Writes the committed manifest only when `LAND_CONFORMANCE_WRITE=1`.
pub fn Write_Requested() -> Option<PathBuf> {

	if std::env::var(Write_Environment).ok().as_deref() != Some("1") {
		return None;
	}

	Some(
		Write_Committed()
			.expect("write ReactorConformance certificate manifest"),
	)
}
