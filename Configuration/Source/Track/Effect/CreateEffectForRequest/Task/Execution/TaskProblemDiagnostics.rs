//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::TaskProblemDiagnostics: streaming task markers to diagnostics
//!
//! ## Contract
//!
//! - `URIOf(BaseDir, File, Location) -> Option<String>`: resolves a captured
//!   problem file path to a canonical `file://` URL according to the owning
//!   matcher's `fileLocation`: `autoDetect` uses an absolute path verbatim and
//!   joins a relative path onto `BaseDir` (the task's cwd) or the process
//!   current directory, `absolute` uses the path verbatim, `relative` always
//!   joins onto `BaseDir`, `search` resolves like `autoDetect`, and a
//!   `file://` string passes through unchanged.
//! - `Entries(BaseDir, Problems, AffectedURIs, IsOpen) ->
//!   Vec<(Owner, Value)>`: groups the engine's problems by diagnostics owner
//!   and resolved URI, keeps only URIs in `AffectedURIs` that satisfy each
//!   problem's `applyTo` scope (`allDocuments`, `openDocuments`,
//!   `closedDocuments` against `IsOpen`), de-duplicates identical markers per
//!   owner/URI and returns `(owner, [[uri, markers], ...])` pairs ready for
//!   `Diagnostic::Manager::Trait::SetDiagnostics`.
//! - `Removal(BaseDir, Removed, Owner, File, Location, Scope, IsOpen) ->
//!   Option<(Owner, Value)>`: builds the empty-marker `SetDiagnostics` payload
//!   that clears the diagnostics of the markers removed by a watching
//!   transition (the captured file's URI, or every URI of the removed markers
//!   when no file was captured), filtered by the same `applyTo` scope.
//! - Marker fields match `MarkerDataDTO`'s camelCase shape: numeric `severity`
//!   (`8`/`4`/`2`), 1-based start/end line and column, `message`, optional
//!   `source` and `code`.
//!
//! ## Limits
//!
//! - Path resolution is lexical: `fileLocation: "search"` resolves like
//!   `autoDetect` (no workspace file search). `applyTo` is evaluated against
//!   the caller's open-document snapshot at publication time.
//! - Does not call the provider; the caller publishes the pairs and drains the
//!   engine's watching transitions to clear markers of previous runs and
//!   background phases.

/// Resolves a captured problem file path to a canonical `file://` URL using
/// the owning matcher's `fileLocation`.
pub(super) fn URIOf(
	BaseDir:Option<&Path>,
	File:&str,
	FileLocation:super::super::ProblemMatchers::FileLocation::Enum,
) -> Option<String> {
	let Text = File.trim();

	if Text.is_empty() {
		return None;
	}

	if Text.starts_with("file://") {
		return Some(Text.to_string());
	}

	let Raw = Path::new(Text);

	let Resolve = |Join:bool| -> Option<std::path::PathBuf> {
		if !Join {
			return Some(Raw.to_path_buf());
		}

		let Base = match BaseDir {
			Some(Base) => Base.to_path_buf(),

			None => std::env::current_dir().ok()?,
		};

		let Joined = Base.join(Raw);

		Some(if Joined.is_absolute() {
			Joined
		} else {
			std::env::current_dir().ok()?.join(Joined)
		})
	};

	use super::super::ProblemMatchers::FileLocation::Enum as Location;

	let mut Absolute = match FileLocation {
		Location::Absolute => Resolve(false)?,

		Location::Relative => Resolve(true)?,

		Location::AutoDetect | Location::Search => {
			Resolve(!Raw.is_absolute())?
		},
	};

	if !Absolute.is_absolute() {
		Absolute = std::env::current_dir().ok()?.join(Absolute);
	}

	Some(crate::VSCode::base::common::uri::URI::file::URL::Fn(&Absolute))
}

/// Builds `(owner, entries)` diagnostics payloads for the affected URIs.
pub(super) fn Entries(
	BaseDir:Option<&Path>,

	Problems:&[super::super::ProblemMatchers::Problem::Struct],

	AffectedURIs:&BBTreeSet<String>,

	IsOpen:&dyn Fn(&str) -> bool,
) -> Vec<(String, Value)> {
	let mut Owners:BBTreeMap<String, BBTreeMap<String, Vec<Value>>> =
		BBTreeMap::new();

	let mut Seen:BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>> =
		BBTreeMap::new();

	for Problem in Problems {
		let Some(URI) = URIOf(BaseDir, &Problem.File, Problem.FileLocation)
		else {
			continue;
		};

		if !AffectedURIs.contains(&URI) {
			continue;
		}

		if !Problem.ApplyTo.Allows(&URI, IsOpen) {
			continue;
		}

		let Marker = MarkerOf(Problem);

		let Key = Marker.to_string();

		if !Seen
			.entry(Problem.Owner.clone())
			.or_default()
			.entry(URI.clone())
			.or_default()
			.insert(Key)
		{
			continue;
		}

		Owners
			.entry(Problem.Owner.clone())
			.or_default()
			.entry(URI)
			.or_default()
			.push(Marker);
	}

	Owners
		.into_iter()
		.map(|(Owner, ByURI)| {
			(
				Owner,
				Value::Array({
					let Eliminated:Vec<Value> = ByURI
						.into_iter()
						.map(|(URI, Markers)| json!([URI, Markers]))
						.collect();

					Eliminated
				}),
			)
		})
		.collect()
}

/// Builds the empty-marker payload clearing the diagnostics of the markers
/// removed by one watching transition.
pub(super) fn Removal(
	BaseDir:Option<&Path>,

	Removed:&[super::super::ProblemMatchers::Problem::Struct],

	Owner:&str,

	File:Option<&str>,

	Location:super::super::ProblemMatchers::FileLocation::Enum,

	Scope:super::super::ProblemMatchers::ApplyTo::Enum,

	IsOpen:&dyn Fn(&str) -> bool,
) -> Option<(String, Value)> {
	let mut URIs:BBTreeSet<String> = BBTreeSet::new();

	for Problem in Removed {
		if Problem.Owner != Owner {
			continue;
		}

		if let Some(URI) = URIOf(BaseDir, &Problem.File, Problem.FileLocation) {
			if Problem.ApplyTo.Allows(&URI, IsOpen) {
				URIs.insert(URI);
			}
		}
	}

	if let Some(File) = File {
		if let Some(URI) = URIOf(BaseDir, File, Location) {
			if Scope.Allows(&URI, IsOpen) {
				URIs.insert(URI);
			}
		}
	}

	if URIs.is_empty() {
		return None;
	}

	Some((
		Owner.to_string(),
		Value::Array(
			URIs.into_iter().map(|URI| json!([URI, []])).collect(),
		),
	))
}

/// Converts one problem marker to the `MarkerDataDTO` JSON shape.
fn MarkerOf(Problem:&super::super::ProblemMatchers::Problem::Struct) -> Value {
	json!({
		"code": Problem.Code,
		"endColumn": Problem.EndColumn,
		"endLineNumber": Problem.EndLine,
		"message": Problem.Message,
		"severity": Problem.Severity.MarkerSeverity(),
		"source": Problem.Source,
		"startColumn": Problem.Column,
		"startLineNumber": Problem.Line,
	})
}

#[cfg(test)]
mod Test {
	/// Problems are grouped by owner and resolved URI; unaffected URIs and
	/// duplicate markers are skipped.
	#[test]
	fn BuildsOwnerEntriesForAffectedURI() {
		let Absolute =
			std::env::temp_dir().join("land-task-diagnostics-test.rs");

		let File = Absolute.to_string_lossy().to_string();

		let URI = URIOf(
			None,
			&File,
			super::super::super::ProblemMatchers::FileLocation::Enum::AutoDetect,
		)
		.expect("absolute path resolves");

		let Problems =
			vec![super::super::super::ProblemMatchers::Problem::Struct {
				Code:Some("E1".to_string()),

				Column:2,

				EndColumn:2,

				EndLine:3,

				File:File.clone(),

				Line:3,

				Message:"boom".to_string(),

				Owner:"probe".to_string(),

				Severity:
					super::super::super::ProblemMatchers::Severity::Enum::Error,

				Source:Some("probe".to_string()),

				FileLocation:
					super::super::super::ProblemMatchers::FileLocation::Enum::AutoDetect,

				ApplyTo:
					super::super::super::ProblemMatchers::ApplyTo::Enum::AllDocuments,
			}];

		let mut Affected = BBTreeSet::new();

		Affected.insert(URI.clone());

		let Published = Entries(
			None,
			&Problems,
			&Affected,
			&|_| false,
		);

		assert_eq!(Published.len(), 1);

		assert_eq!(Published[0].0, "probe");

		let Array = Published[0].1.as_array().unwrap();

		assert_eq!(Array.len(), 1);

		assert_eq!(Array[0][0], json!(URI));

		assert_eq!(Array[0][1][0]["severity"], json!(8));

		assert_eq!(Array[0][1][0]["startLineNumber"], json!(3));

		assert_eq!(Array[0][1][0]["message"], json!("boom"));

		assert!(Entries(
			None,
			&Problems,
			&BBTreeSet::new(),
			&|_| false,
		)
		.is_empty());

		// `openDocuments` publishes only when the URI is open; `closedDocuments`
		// publishes only when it is not.
		let mut OpenOnly = Problems.clone();
		OpenOnly[0].ApplyTo =
			super::super::super::ProblemMatchers::ApplyTo::Enum::OpenDocuments;
		assert!(Entries(
			None,
			&OpenOnly,
			&Affected,
			&|_| false,
		)
		.is_empty());

		assert_eq!(
			Entries(
				None,
				&OpenOnly,
				&Affected,
				&|Candidate| Candidate == URI,
			)
			.len(),
			1
		);

		let mut ClosedOnly = Problems.clone();
		ClosedOnly[0].ApplyTo =
			super::super::super::ProblemMatchers::ApplyTo::Enum::ClosedDocuments;
		assert!(Entries(
			None,
			&ClosedOnly,
			&Affected,
			&|Candidate| Candidate == URI,
		)
		.is_empty());

		// `relative` joins a relative captured path onto the base directory;
		// `absolute` keeps an absolute path verbatim.
		let Workspace = std::env::temp_dir().join("land-task-workspace");

		let Relative = URIOf(
			Some(&Workspace),
			"src/main.rs",
			super::super::super::ProblemMatchers::FileLocation::Enum::Relative,
		)
		.expect("relative path resolves");

		assert!(Relative.to_ascii_lowercase().contains("/land-task-workspace/src/main.rs"));

		let Other = std::env::temp_dir().join("land-task-other").join("main.rs");

		let Absolute = URIOf(
			Some(&Workspace),
			&Other.to_string_lossy(),
			super::super::super::ProblemMatchers::FileLocation::Enum::Absolute,
		)
		.expect("absolute path resolves");

		assert!(Absolute.to_ascii_lowercase().contains("/land-task-other/main.rs"));

		// A removal payload clears every removed marker URI and honours scope.
		let RemovalPayload = Removal(
			None,
			&Problems,
			"probe",
			None,
			super::super::super::ProblemMatchers::FileLocation::Enum::AutoDetect,
			super::super::super::ProblemMatchers::ApplyTo::Enum::AllDocuments,
			&|_| false,
		)
		.expect("removal payload");

		assert_eq!(RemovalPayload.0, "probe");

		let RemovalArray = RemovalPayload.1.as_array().unwrap();

		assert_eq!(RemovalArray.len(), 1);

		assert_eq!(RemovalArray[0][0], json!(URI));

		assert!(RemovalArray[0][1].as_array().unwrap().is_empty());
	}

	use super::*;
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
