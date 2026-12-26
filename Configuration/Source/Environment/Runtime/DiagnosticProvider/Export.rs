//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::Export: diagnostics export helpers
//!
//! ## Contract
//!
//! - `Format`: `Json` (full machine-readable envelope), `Summary` (counts only)
//!   or `Sarif` (SARIF 2.1.0 log with one `result` per marker).
//! - `FormatOf(&Value) -> Result<Option<Format>, Error_Common::Enum>`: parses
//!   the `export` filter value: `false`/`null` disables export, `true` or `{
//!   "format": ... }` selects `json` by default, and the strings `json`,
//!   `full`, `summary` and `sarif` select their format. Other values are
//!   refused with `InvalidArgument`.
//! - `Fn(&[(String, Vec<MarkerDataDTO>)], &Format) -> Value`: builds a
//!   deterministic export from already-filtered resources; resources are
//!   emitted sorted by URI and markers keep their stored order.
//!   - JSON envelope: `{ version: 1, format: "json", summary: { resources,
//!     markers, bySeverity: { error, warning, information, hint, other } },
//!     diagnostics: [ { uri, markers: [MarkerDataDTO...] } ] }`.
//!   - Summary envelope: `{ version: 1, format: "summary", summary: {...} }`.
//!   - SARIF: `{ version: "2.1.0", $schema: "...", runs: [ { tool: { driver: {
//!     name: "Land", informationUri } }, results: [ { ruleId?, level, message:
//!     { text }, locations: [ { physicalLocation: { artifactLocation: { uri },
//!     region: { startLine, startColumn, endLine, endColumn } } } ],
//!     properties?: { source?, tags?, origin? } } ] } ] }`.
//! - `AsStr` returns the wire name of a format (`json`, `summary`, `sarif`).
//!
//! ## Limits
//!
//! - Export does not write files; it returns a `serde_json::Value` for the
//!   caller to serialize or persist.
//! - Export is deterministic (no timestamp) so identical inputs compare
//!   byte-for-byte and can be cached.
//! - SARIF `level` maps 8 -> `"error"`, 4 -> `"warning"`, 2 and 1 -> `"note"`,
//!   anything else -> `"none"`. Regions are clamped to SARIF's 1-based minimum
//!   (`startLine >= 1`, `endLine >= startLine`, columns `>= 1`).
//! - SARIF emits no `rules` metadata, `fixes` or `relatedLocations`; only
//!   `ruleId`, level, message, primary location and basic properties.

/// Supported export formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Format {
	/// Full JSON envelope with every marker.
	Json,

	/// Counts only.
	Summary,

	/// SARIF 2.1.0 log.
	Sarif,
}

impl Format {
	/// Wire name of the format.
	pub(crate) fn AsStr(&self) -> &'static str {
		match self {
			Format::Json => "json",

			Format::Summary => "summary",

			Format::Sarif => "sarif",
		}
	}
}

/// Parses the `export` filter value.
pub(crate) fn FormatOf(
	Raw:&Value,
) -> Result<Option<Format>, Error_Common::Enum> {
	match Raw {
		Value::Null => Ok(None),

		Value::Bool(false) => Ok(None),

		Value::Bool(true) => Ok(Some(Format::Json)),

		Value::String(Name) => {
			match Name.as_str() {
				"json" | "full" => Ok(Some(Format::Json)),

				"summary" => Ok(Some(Format::Summary)),

				"sarif" | "sarif2.1" | "sarif-2.1.0" => Ok(Some(Format::Sarif)),

				Other => {
					Err(Error_Common::Enum::InvalidArgument {
						ArgumentName:"export".to_string(),

						Reason:format!(
							"Unknown export format '{}': expected json, summary or sarif",
							Other
						),
					})
				},
			}
		},

		Value::Object(Map) => {
			match Map.get("format") {
				Some(Inner) => FormatOf(Inner),

				None => Ok(Some(Format::Json)),
			}
		},

		Other => {
			Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"export".to_string(),

				Reason:format!(
					"Expected a boolean, a format name or {{ format }} object, \
				 got: {}",
					Other
				),
			})
		},
	}
}

/// Builds the export value for `Resources` in `Format`.
pub(crate) fn Fn(
	Resources:&[(String, Vec<MarkerDataDTO>)],
	Format:&Format,
) -> Value {
	let mut Sorted:Vec<&(String, Vec<MarkerDataDTO>)> =
		Resources.iter().collect();

	Sorted.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let Summary = SummaryOf(Resources);

	match Format {
		Format::Summary => {
			json!({
				"version": 1,
				"format": "summary",
				"summary": Summary,
			})
		},

		Format::Json => {
			let Diagnostics:Vec<Value> = Sorted
				.iter()
				.map(|Pair| {
					let Uri = &Pair.0;

					let Markers = &Pair.1;

					json!({ "uri": Uri, "markers": Markers })
				})
				.collect();

			json!({
				"version": 1,
				"format": "json",
				"summary": Summary,
				"diagnostics": Diagnostics,
			})
		},

		Format::Sarif => {
			let mut Results:Vec<Value> = Vec::new();

			for Pair in &Sorted {
				let Uri = &Pair.0;

				let Markers = &Pair.1;

				for Marker in Markers.iter() {
					Results.push(SarifResult(Uri, Marker));
				}
			}

			json!({
				"$schema": "https://json.schemastore.org/sarif-2.1.0.json",
				"version": "2.1.0",
				"runs": [{
					"tool": {
						"driver": {
							"name": "Land",
							"informationUri": "https://github.com/CodeEditorLand/Land",
						},
					},
					"results": Results,
				}],
			})
		},
	}
}

/// Counts resources, markers and markers per severity.
pub(crate) fn SummaryOf(Resources:&[(String, Vec<MarkerDataDTO>)]) -> Value {
	let mut Markers = 0u64;

	let mut Error = 0u64;

	let mut Warning = 0u64;

	let mut Information = 0u64;

	let mut Hint = 0u64;

	let mut Other = 0u64;

	for (_, Items) in Resources {
		for Marker in Items {
			Markers += 1;

			match Marker.Severity {
				8 => Error += 1,

				4 => Warning += 1,

				2 => Information += 1,

				1 => Hint += 1,

				_ => Other += 1,
			}
		}
	}

	json!({
		"resources": Resources.len(),
		"markers": Markers,
		"bySeverity": {
			"error": Error,
			"warning": Warning,
			"information": Information,
			"hint": Hint,
			"other": Other,
		},
	})
}

fn SarifResult(Uri:&str, Marker:&MarkerDataDTO) -> Value {
	let StartLine = Marker.StartLineNumber.max(1);

	let EndLine = Marker.EndLineNumber.max(StartLine);

	let StartColumn = Marker.StartColumn.max(1);

	let EndColumn = Marker.EndColumn.max(1);

	let Level = match Marker.Severity {
		8 => "error",

		4 => "warning",

		2 => "note",

		1 => "note",

		_ => "none",
	};

	let mut Result = serde_json::Map::new();

	Result.insert("level".to_string(), json!(Level));

	Result.insert("message".to_string(), json!({ "text": Marker.Message }));

	Result.insert(
		"locations".to_string(),
		json!([{
			"physicalLocation": {
				"artifactLocation": { "uri": Uri },
				"region": {
					"startLine": StartLine,
					"startColumn": StartColumn,
					"endLine": EndLine,
					"endColumn": EndColumn,
				},
			},
		}]),
	);

	if let Some(Code) =
		Marker.Code.as_ref().and_then(super::Suppression::CodeOf)
	{
		if !Code.is_empty() {
			Result.insert("ruleId".to_string(), json!(Code));
		}
	}

	let mut Properties = serde_json::Map::new();

	if let Some(Source) = &Marker.Source {
		Properties.insert("source".to_string(), json!(Source));
	}

	if let Some(Tags) = &Marker.Tags {
		Properties.insert("tags".to_string(), json!(Tags));
	}

	if let Some(Origin) = &Marker.Origin {
		Properties.insert("origin".to_string(), json!(Origin));
	}

	if !Properties.is_empty() {
		Result.insert("properties".to_string(), Value::Object(Properties));
	}

	Value::Object(Result)
}

use serde_json::{Value, json};
use Common::Error::Common as Error_Common;

use crate::ApplicationState::DTO::Marker::MarkerDataDTO::Struct as MarkerDataDTO;
