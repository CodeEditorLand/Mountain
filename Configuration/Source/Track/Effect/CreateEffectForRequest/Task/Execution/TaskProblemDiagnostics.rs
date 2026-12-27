//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::TaskProblemDiagnostics: streaming task markers to diagnostics
//!
//! ## Contract
//!
//! - `URIOf(BaseDir, File) -> Option<String>`: resolves a captured problem file
//!   path to a canonical `file://` URL: an already-absolute path is used
//!   verbatim, a relative path is joined onto `BaseDir` (the task's cwd) or the
//!   process current directory, and a `file://` string passes through.
//! - `Entries(BaseDir, Problems, AffectedURIs) -> Vec<(Owner, Value)>`: groups
//!   the engine's problems by diagnostics owner and resolved URI, keeps only
//!   URIs in `AffectedURIs`, de-duplicates identical markers per owner/URI and
//!   returns `(owner, [[uri, markers], ...])` pairs ready for
//!   `Diagnostic::Manager::Trait::SetDiagnostics`.
//! - Marker fields match `MarkerDataDTO`'s camelCase shape: numeric `severity`
//!   (`8`/`4`/`2`), 1-based start/end line and column, `message`, optional
//!   `source` and `code`.
//!
//! ## Limits
//!
//! - Path resolution is lexical: `fileLocation` (`absolute`/`relative`/
//!   `autoDetect`/`search`) and `applyTo` are not modelled, so a captured path
//!   that is not absolute is resolved against the task cwd regardless of the
//!   matcher's `fileLocation` setting.
//! - Does not call the provider; the caller publishes the pairs and owns marker
//!   cleanup for previous runs/background phases.

/// Resolves a captured problem file path to a canonical `file://` URL.
pub(super) fn URIOf(BaseDir:Option<&Path>, File:&str) -> Option<String> {
	let Text = File.trim();

	if Text.is_empty() {
		return None;
	}

	if Text.starts_with("file://") {
		return Some(Text.to_string());
	}

	let Raw = Path::new(Text);

	let Absolute = if Raw.is_absolute() {
		Raw.to_path_buf()
	} else {
		let Base = match BaseDir {
			Some(Base) => Base.to_path_buf(),

			None => std::env::current_dir().ok()?,
		};

		let Joined = Base.join(Raw);

		if Joined.is_absolute() {
			Joined
		} else {
			std::env::current_dir().ok()?.join(Joined)
		}
	};

	Some(crate::VSCode::base::common::uri::URI::file::URL::Fn(&Absolute))
}

/// Builds `(owner, entries)` diagnostics payloads for the affected URIs.
pub(super) fn Entries(
	BaseDir:Option<&Path>,

	Problems:&[super::super::ProblemMatchers::Problem::Struct],

	AffectedURIs:&BBTreeSet<String>,
) -> Vec<(String, Value)> {
	let mut Owners:BBTreeMap<String, BBTreeMap<String, Vec<Value>>> =
		BBTreeMap::new();

	let mut Seen:BBTreeMap<String, BBTreeMap<String, BBTreeSet<String>>> =
		BBTreeMap::new();

	for Problem in Problems {
		let Some(URI) = URIOf(BaseDir, &Problem.File) else {
			continue;
		};

		if !AffectedURIs.contains(&URI) {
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

		let URI = URIOf(None, &File).expect("absolute path resolves");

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
			}];

		let mut Affected = BBTreeSet::new();

		Affected.insert(URI.clone());

		let Published = Entries(None, &Problems, &Affected);

		assert_eq!(Published.len(), 1);

		assert_eq!(Published[0].0, "probe");

		let Array = Published[0].1.as_array().unwrap();

		assert_eq!(Array.len(), 1);

		assert_eq!(Array[0][0], json!(URI));

		assert_eq!(Array[0][1][0]["severity"], json!(8));

		assert_eq!(Array[0][1][0]["startLineNumber"], json!(3));

		assert_eq!(Array[0][1][0]["message"], json!("boom"));

		assert!(Entries(None, &Problems, &BBTreeSet::new()).is_empty());
	}

	use super::*;
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Value, json};
