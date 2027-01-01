//! # LibraryMountain::Environment::Runtime::DiagnosticProvider::Test: pure-logic tests
//!
//! Tests cover the suppression rules, filter parsing/matching/scoping,
//! bounded history retention and queries, export serialization and the
//! content-addressed cache key/store. They exercise no Tauri application
//! state and need no async runtime.

fn Marker(
	Severity:u32,

	Source:Option<&str>,

	Code:Option<Value>,

	Tags:Option<Vec<u32>>,
) -> MarkerDataDTO {

	MarkerDataDTO {
		Severity,

		Message:format!("message-{}", Severity),

		StartLineNumber:1,

		StartColumn:1,

		EndLineNumber:1,

		EndColumn:2,

		Source:Source.map(|Text| Text.to_string()),

		Code,

		Tags,

		..Default::default()
	}
}

#[test]
fn suppression_rules_match_configured_fields() {

	let Eslint =
		Marker(4, Some("eslint"), Some(json!("no-unused-vars")), Some(vec![1]));

	let Rustc = Marker(
		8,

		Some("rustc"),

		Some(json!({ "value":"E0308" })),

		Some(vec![2]),
	);

	let BySource = Suppression::Rule::SuppressionRuleRow {
		Source:Some("eslint".to_string()),

		..Default::default()
	};

	assert!(BySource.Matches("owner-a", "file:///a.ts", &Eslint));

	assert!(!BySource.Matches("owner-a", "file:///a.ts", &Rustc));

	let ByCode = Suppression::Rule::SuppressionRuleRow {
		Code:Some(json!("no-unused-vars")),

		..Default::default()
	};

	assert!(ByCode.Matches("owner-a", "file:///a.ts", &Eslint));

	assert!(!ByCode.Matches("owner-a", "file:///a.ts", &Rustc));

	assert!(
		Suppression::Rule::SuppressionRuleRow {
			Code:Some(json!("E0308")),
			..Default::default()
		}
		.Matches("owner-a", "file:///a.rs", &Rustc)
	);

	let BySeverity =
		Suppression::Rule::SuppressionRuleRow { Severity:Some(4), ..Default::default() };

	assert!(BySeverity.Matches("owner-a", "file:///a.ts", &Eslint));

	assert!(!BySeverity.Matches("owner-a", "file:///a.rs", &Rustc));

	let ByTag = Suppression::Rule::SuppressionRuleRow { Tag:Some(2), ..Default::default() };

	assert!(ByTag.Matches("owner-a", "file:///a.rs", &Rustc));

	assert!(!ByTag.Matches("owner-a", "file:///a.ts", &Eslint));

	let ByResource = Suppression::Rule::SuppressionRuleRow {
		Resource:Some("file:///gen/*".to_string()),

		..Default::default()
	};

	assert!(ByResource.Matches("owner-a", "file:///gen/a.ts", &Eslint));

	assert!(!ByResource.Matches("owner-a", "file:///src/a.ts", &Eslint));

	let ByOwner = Suppression::Rule::SuppressionRuleRow {
		Owner:Some("owner-b".to_string()),

		..Default::default()
	};

	assert!(ByOwner.Matches("owner-b", "file:///a.ts", &Eslint));

	assert!(!ByOwner.Matches("owner-a", "file:///a.ts", &Eslint));

	// Every configured field must match (AND).
	let Combined = Suppression::Rule::SuppressionRuleRow {
		Source:Some("eslint".to_string()),

		Tag:Some(2),

		..Default::default()
	};

	assert!(!Combined.Matches("owner-a", "file:///a.ts", &Eslint));

	// An empty rule never suppresses.
	assert!(!Suppression::Rule::SuppressionRuleRow::default().Matches(
		"owner-a",

		"file:///a.ts",

		&Eslint
	));

	assert_eq!(Suppression::CodeOf(&json!(42)), Some("42".to_string()));

	assert_eq!(
		Suppression::CodeOf(&json!({ "value":"E0308", "target":"x" })),

		Some("E0308".to_string())
	);

	assert_eq!(Suppression::CodeOf(&json!(null)), None);
}

#[test]
fn suppression_rules_resolve_inline_and_registered() {

	assert!(
		Suppression::RulesOf(&json!(false))
			.unwrap_or_else(|_| panic!("false"))
			.is_empty()
	);

	assert!(
		Suppression::RulesOf(&json!(null))
			.unwrap_or_else(|_| panic!("null"))
			.is_empty()
	);

	let Inline = Suppression::RulesOf(&json!({ "source":"eslint" }))
		.unwrap_or_else(|_| panic!("object"));

	assert_eq!(Inline.len(), 1);

	assert_eq!(Inline[0].Source.as_deref(), Some("eslint"));

	assert_eq!(
		Suppression::RulesOf(&json!([{ "source":"eslint" }, { "severity":1 }]))
			.unwrap_or_else(|_| panic!("array"))
			.len(),

		2
	);

	assert!(Suppression::RulesOf(&json!("eslint")).is_err());

	// Registered rules: `true` resolves to the registry snapshot and the
	// revision bumps on every change.
	let Before = Suppression::Revision();

	assert_eq!(
		Suppression::Replace(vec![Suppression::Rule::SuppressionRuleRow {
			Source:Some("rustc".to_string()),

			..Default::default()
		}]),

		1
	);

	let AfterReplace = Suppression::Revision();

	assert!(AfterReplace > Before);

	assert_eq!(
		Suppression::Add(Suppression::Rule::SuppressionRuleRow {
			Tag:Some(1),

			..Default::default()
		}),

		2
	);

	let AfterAdd = Suppression::Revision();

	assert!(AfterAdd > AfterReplace);

	assert_eq!(
		Suppression::RulesOf(&json!(true))
			.unwrap_or_else(|_| panic!("true"))
			.len(),

		2
	);

	Suppression::Clear();

	assert!(Suppression::All().is_empty());

	assert!(Suppression::Revision() > AfterAdd);
}

#[test]
fn filter_parses_legacy_and_extended_keys() {

	let Default = Filter::Spec::Parse(None).unwrap_or_else(|_| panic!("none"));

	assert!(Default.URIKey.is_none());

	assert!(Default.SeverityCap.is_none());

	assert!(!Default.SuppressionActive);

	assert_eq!(
		Filter::Spec::Parse(Some(&json!("file:///a.rs")))
			.unwrap_or_else(|_| panic!("legacy"))
			.URIKey
			.as_deref(),

		Some("file:///a.rs")
	);

	let Extended = Filter::Spec::Parse(Some(&json!({
		"code": "E0308",
		"export": "sarif",
		"history": { "limit": 5, "sinceSequence": 2 },
		"owner": "rustc",
		"scheme": "file",
		"severity": 4,
		"source": ["rustc", "clippy"],
		"suppress": { "severity": 1 },
		"tag": 1,
		"uri": "file:///a.rs",
		"workspaceFolder": "file:///work"
	})))
	.unwrap_or_else(|_| panic!("extended"));

	assert_eq!(Extended.URIKey.as_deref(), Some("file:///a.rs"));

	assert_eq!(Extended.SeverityCap, Some(4));

	assert_eq!(Extended.Owners, Some(vec!["rustc".to_string()]));

	assert_eq!(
		Extended.Sources,

		Some(vec!["rustc".to_string(), "clippy".to_string()])
	);

	assert_eq!(Extended.Codes, Some(vec!["E0308".to_string()]));

	assert_eq!(Extended.Tags, Some(vec![1u32]));

	assert_eq!(Extended.Schemes, Some(vec!["file".to_string()]));

	assert_eq!(
		Extended.WorkspaceFolders,

		Some(vec!["file:///work".to_string()])
	);

	assert!(Extended.SuppressionActive);

	assert_eq!(Extended.Suppression.len(), 1);

	assert_eq!(Extended.Export, Some(Export::Format::Sarif));

	assert_eq!(
		Extended.History.as_ref().and_then(|Query| Query.Limit),

		Some(5)
	);

	assert_eq!(
		Extended.History.as_ref().and_then(|Query| Query.SinceSequence),

		Some(2)
	);

	assert!(Extended.DropsEmptyResources());

	assert!(Filter::Spec::Parse(Some(&json!({ "history":"yes" }))).is_err());

	assert!(Filter::Spec::Parse(Some(&json!({ "export":"xml" }))).is_err());

	assert!(
		Filter::Spec::Parse(Some(&json!({ "suppress":"eslint" }))).is_err()
	);
}

#[test]
fn filter_matches_markers_by_severity_source_code_tag_and_suppression() {

	let Error = Marker(8, Some("rustc"), Some(json!("E0308")), Some(vec![1]));

	let Warning =
		Marker(4, Some("eslint"), Some(json!("no-unused-vars")), Some(vec![2]));

	let Info = Marker(2, None, None, None);

	let Spec = Filter::Spec::Parse(Some(&json!({ "severity":4 })))
		.unwrap_or_else(|_| panic!("severity"));

	assert!(!Spec.MarkerMatches("o", "file:///a.rs", &Error));

	assert!(Spec.MarkerMatches("o", "file:///a.ts", &Warning));

	assert!(Spec.MarkerMatches("o", "file:///a.ts", &Info));

	let Spec = Filter::Spec::Parse(Some(&json!({ "source":"rustc" })))
		.unwrap_or_else(|_| panic!("source"));

	assert!(Spec.MarkerMatches("o", "file:///a.rs", &Error));

	assert!(!Spec.MarkerMatches("o", "file:///a.ts", &Warning));

	let Spec = Filter::Spec::Parse(Some(
		&json!({ "code":["E0308", "no-unused-vars"] }),
	))
	.unwrap_or_else(|_| panic!("code"));

	assert!(Spec.MarkerMatches("o", "file:///a.rs", &Error));

	assert!(Spec.MarkerMatches("o", "file:///a.ts", &Warning));

	assert!(!Spec.MarkerMatches("o", "file:///a.ts", &Info));

	let Spec = Filter::Spec::Parse(Some(&json!({ "tag":2 })))
		.unwrap_or_else(|_| panic!("tag"));

	assert!(!Spec.MarkerMatches("o", "file:///a.rs", &Error));

	assert!(Spec.MarkerMatches("o", "file:///a.ts", &Warning));

	assert!(!Spec.MarkerMatches("o", "file:///a.ts", &Info));

	let Spec =
		Filter::Spec::Parse(Some(&json!({ "suppress":{ "source":"eslint" } })))
			.unwrap_or_else(|_| panic!("suppress"));

	assert!(Spec.MarkerMatches("o", "file:///a.rs", &Error));

	assert!(!Spec.MarkerMatches("o", "file:///a.ts", &Warning));

	assert!(Spec.IsSuppressed("o", "file:///a.ts", &Warning));

	assert!(!Spec.IsSuppressed("o", "file:///a.rs", &Error));

	assert!(Spec.DropsEmptyResources());
}

#[test]
fn filter_scopes_uri_by_owner_scheme_authority_and_workspace_folder() {

	let Remote = "vscode-remote://ssh-remote+host/work/a.rs";

	let Local = "file:///work/a.rs";

	let Spec = Filter::Spec::Parse(Some(&json!({
		"owner": "remote-owner",
		"remoteAuthority": "ssh-remote+host",
		"scheme": "vscode-remote"
	})))
	.unwrap_or_else(|_| panic!("remote"));

	assert!(Spec.URIMatches("remote-owner", Remote));

	assert!(!Spec.URIMatches("other-owner", Remote));

	assert!(!Spec.URIMatches("remote-owner", Local));

	let Spec =
		Filter::Spec::Parse(Some(&json!({ "workspaceFolder":"file:///work" })))
			.unwrap_or_else(|_| panic!("folder"));

	assert!(Spec.URIMatches("o", "file:///work/a.rs"));

	assert!(Spec.URIMatches("o", "file:///work"));

	assert!(Spec.URIMatches("o", "file:///work/sub/b.rs"));

	assert!(!Spec.URIMatches("o", "file:///workspace/a.rs"));

	let Spec =
		Filter::Spec::Parse(Some(&json!({ "authority":"ssh-remote+host" })))
			.unwrap_or_else(|_| panic!("authority"));

	assert!(Spec.URIMatches("o", Remote));

	assert!(!Spec.URIMatches("o", Local));

	let Spec = Filter::Spec::Parse(Some(
		&json!({ "owner":["a", "b"], "uri":"file:///work/a.rs" }),
	))
	.unwrap_or_else(|_| panic!("uri-owner"));

	assert!(Spec.URIMatches("a", Local));

	assert!(!Spec.URIMatches("c", Local));

	assert!(!Spec.URIMatches("a", "file:///work/b.rs"));
}

#[test]
fn history_is_bounded_and_queries_newest_first() {

	let mut HistoryState = History::State::default();

	assert_eq!(HistoryState.Capacity, 256);

	assert_eq!(HistoryState.PerOwnerCapacity, 64);

	HistoryState.Capacity = 3;

	HistoryState.PerOwnerCapacity = 2;

	// Per-owner bound 2 evicted A1.
	assert_eq!(
		History::Record(
			&mut HistoryState,

			"owner-a",

			"file:///a1.rs",

			vec![Marker(4, Some("eslint"), None, None)],

			false,

			"set",

			10,
		),

		1
	);

	assert_eq!(
		History::Record(
			&mut HistoryState,

			"owner-a",

			"file:///a2.rs",

			vec![],

			true,

			"clear",

			20,
		),

		2
	);

	assert_eq!(
		History::Record(
			&mut HistoryState,

			"owner-a",

			"file:///a3.rs",

			vec![Marker(8, Some("rustc"), None, None)],

			false,

			"set",

			30,
		),

		3
	);

	assert_eq!(HistoryState.Entries.len(), 2);

	assert!(HistoryState.Entries.iter().all(|Each| Each.Owner == "owner-a"));

	assert_eq!(HistoryState.Entries[0].URI, "file:///a2.rs");

	assert_eq!(HistoryState.Entries[1].URI, "file:///a3.rs");

	// Global bound 3 evicted the oldest remaining entry (A2).
	assert_eq!(
		History::Record(
			&mut HistoryState,

			"owner-b",

			"file:///b1.rs",

			vec![],

			false,

			"clear",

			40,
		),

		4
	);

	assert_eq!(
		History::Record(
			&mut HistoryState,

			"owner-b",

			"file:///b2.rs",

			vec![Marker(2, Some("ts"), None, None)],

			false,

			"set",

			50,
		),

		5
	);

	assert_eq!(HistoryState.Entries.len(), 3);

	assert_eq!(HistoryState.Entries[0].URI, "file:///a3.rs");

	assert_eq!(HistoryState.Entries[1].URI, "file:///b1.rs");

	assert_eq!(HistoryState.Entries[2].URI, "file:///b2.rs");

	let Newest = History::Query(&HistoryState, None, None, None, 10);

	assert_eq!(Newest.len(), 3);

	assert_eq!(Newest[0].Sequence, 5);

	assert_eq!(Newest[1].Sequence, 4);

	assert_eq!(Newest[2].Sequence, 3);

	let Limited = History::Query(&HistoryState, None, None, None, 2);

	assert_eq!(Limited.len(), 2);

	assert_eq!(Limited[0].Sequence, 5);

	assert_eq!(Limited[1].Sequence, 4);

	let Owned = History::Query(
		&HistoryState,

		Some(&["owner-a".to_string()][..]),

		None,

		None,

		10,
	);

	assert_eq!(Owned.len(), 1);

	assert_eq!(Owned[0].URI, "file:///a3.rs");

	let OneURI =
		History::Query(&HistoryState, None, Some("file:///b2.rs"), None, 10);

	assert_eq!(OneURI.len(), 1);

	assert_eq!(OneURI[0].Sequence, 5);

	let Since = History::Query(&HistoryState, None, None, Some(4), 10);

	assert_eq!(Since.len(), 2);

	assert_eq!(Since[0].Sequence, 5);

	assert_eq!(Since[1].Sequence, 4);

	assert!(History::Query(&HistoryState, None, None, None, 0).is_empty());
}

#[test]
fn history_entry_serializes_camel_case() {

	let Entry = History::Entry::HistoryEntryRowType {
		Sequence:7,

		TimestampMillis:1234,

		Owner:"eslint".to_string(),

		URI:"file:///a.ts".to_string(),

		Markers:vec![Marker(
			4,

			Some("eslint"),

			Some(json!("no-unused-vars")),

			None,
		)],

		Truncated:false,

		Kind:"set".to_string(),
	};

	let Serialized = serde_json::to_value(&Entry).expect("entry serializes");

	assert_eq!(Serialized.get("sequence").and_then(Value::as_u64), Some(7));

	assert_eq!(
		Serialized.get("timestampMillis").and_then(Value::as_u64),

		Some(1234)
	);

	assert_eq!(Serialized.get("owner").and_then(Value::as_str), Some("eslint"));

	assert_eq!(
		Serialized.get("uri").and_then(Value::as_str),

		Some("file:///a.ts")
	);

	assert_eq!(Serialized.get("kind").and_then(Value::as_str), Some("set"));

	assert_eq!(
		Serialized.get("truncated").and_then(Value::as_bool),

		Some(false)
	);

	assert_eq!(
		Serialized.pointer("/markers/0/severity").and_then(Value::as_u64),

		Some(4)
	);
}

#[test]
fn export_builds_json_summary_and_sarif() {

	let Resources = vec![
		(
			"file:///b.ts".to_string(),

			vec![Marker(
				4,

				Some("eslint"),

				Some(json!("no-unused-vars")),

				Some(vec![1]),
			)],
		),

		(
			"file:///a.rs".to_string(),

			vec![Marker(
				8,

				Some("rustc"),

				Some(json!({ "value":"E0308" })),

				None,
			)],
		),
	];

	let JSONExport = Export::Fn(&Resources, &Export::Format::JSON);

	assert_eq!(JSONExport.get("version").and_then(Value::as_u64), Some(1));

	assert_eq!(JSONExport.get("format").and_then(Value::as_str), Some("json"));

	assert_eq!(
		JSONExport.pointer("/summary/resources").and_then(Value::as_u64),

		Some(2)
	);

	assert_eq!(
		JSONExport.pointer("/summary/markers").and_then(Value::as_u64),

		Some(2)
	);

	assert_eq!(
		JSONExport.pointer("/summary/bySeverity/error").and_then(Value::as_u64),

		Some(1)
	);

	assert_eq!(
		JSONExport
			.pointer("/summary/bySeverity/warning")
			.and_then(Value::as_u64),

		Some(1)
	);

	assert_eq!(
		JSONExport.pointer("/diagnostics/0/uri").and_then(Value::as_str),

		Some("file:///a.rs")
	);

	assert_eq!(
		JSONExport.pointer("/diagnostics/1/uri").and_then(Value::as_str),

		Some("file:///b.ts")
	);

	assert_eq!(
		JSONExport
			.pointer("/diagnostics/0/markers/0/severity")
			.and_then(Value::as_u64),

		Some(8)
	);

	let Summary = Export::Fn(&Resources, &Export::Format::Summary);

	assert_eq!(Summary.get("format").and_then(Value::as_str), Some("summary"));

	assert!(Summary.get("diagnostics").is_none());

	assert_eq!(
		Summary.pointer("/summary/markers").and_then(Value::as_u64),

		Some(2)
	);

	let Sarif = Export::Fn(&Resources, &Export::Format::Sarif);

	assert_eq!(Sarif.get("version").and_then(Value::as_str), Some("2.1.0"));

	assert_eq!(
		Sarif.pointer("/runs/0/tool/driver/name").and_then(Value::as_str),

		Some("Land")
	);

	let Results = Sarif
		.pointer("/runs/0/results")
		.and_then(Value::as_array)
		.expect("sarif results");

	assert_eq!(Results.len(), 2);

	assert_eq!(Results[0].get("level").and_then(Value::as_str), Some("error"));

	assert_eq!(Results[0].get("ruleId").and_then(Value::as_str), Some("E0308"));

	assert_eq!(
		Results[0].pointer("/message/text").and_then(Value::as_str),

		Some("message-8")
	);

	assert_eq!(
		Results[0]
			.pointer("/locations/0/physicalLocation/artifactLocation/uri")
			.and_then(Value::as_str),

		Some("file:///a.rs")
	);

	assert_eq!(
		Results[0]
			.pointer("/locations/0/physicalLocation/region/startLine")
			.and_then(Value::as_u64),

		Some(1)
	);

	assert_eq!(
		Results[0].pointer("/properties/source").and_then(Value::as_str),

		Some("rustc")
	);

	assert_eq!(
		Results[1].get("level").and_then(Value::as_str),

		Some("warning")
	);

	assert_eq!(
		Results[1].get("ruleId").and_then(Value::as_str),

		Some("no-unused-vars")
	);

	assert_eq!(
		Export::FormatOf(&json!(false)).unwrap_or_else(|_| panic!("false")),

		None
	);

	assert_eq!(
		Export::FormatOf(&json!(true)).unwrap_or_else(|_| panic!("true")),

		Some(Export::Format::JSON)
	);

	assert_eq!(
		Export::FormatOf(&json!("summary"))
			.unwrap_or_else(|_| panic!("summary")),

		Some(Export::Format::Summary)
	);

	assert_eq!(
		Export::FormatOf(&json!({ "format":"sarif" }))
			.unwrap_or_else(|_| panic!("object")),

		Some(Export::Format::Sarif)
	);

	assert!(Export::FormatOf(&json!("xml")).is_err());

	assert_eq!(Export::Format::Sarif.AsStr(), "sarif");
}

#[test]
fn cache_keys_are_deterministic_and_content_sensitive() {

	let Snapshot = || -> Vec<(String, BBTreeMap<String, Vec<MarkerDataDTO>>)> {
		vec![(
			"eslint".to_string(),

			BBTreeMap::from([
				(
					"file:///b.ts".to_string(),

					vec![Marker(
						4,

						Some("eslint"),

						Some(json!("no-unused-vars")),

						None,
					)],
				),

				(
					"file:///a.ts".to_string(),

					vec![Marker(2, Some("eslint"), None, Some(vec![1]))],
				),
			]),
		)]
	};

	let Filter = json!({ "owner":"eslint", "severity":4 });

	let Base = Cache::KeyOf(&Snapshot(), Some(&Filter), 0, 0);

	assert_eq!(Base, Cache::KeyOf(&Snapshot(), Some(&Filter), 0, 0));

	// Reordered filter object keys hash the same (canonical hashing).
	let Reordered = json!({ "owner":"eslint", "severity":4 });

	assert_eq!(Base, Cache::KeyOf(&Snapshot(), Some(&Reordered), 0, 0));

	// Different filter, registry revision or generation yields a different key.
	assert_ne!(
		Base,

		Cache::KeyOf(&Snapshot(), Some(&json!({ "severity":8 })), 0, 0)
	);

	assert_ne!(Base, Cache::KeyOf(&Snapshot(), Some(&Filter), 1, 0));

	assert_ne!(Base, Cache::KeyOf(&Snapshot(), Some(&Filter), 0, 1));

	// Changed marker content yields a different key.
	let mut Changed = Snapshot();

	Changed[0].1.get_mut("file:///a.ts").expect("resource").push(Marker(
		8,

		Some("rustc"),

		None,

		None,
	));

	assert_ne!(Base, Cache::KeyOf(&Changed, Some(&Filter), 0, 0));

	// Changed URI set yields a different key.
	let mut Removed = Snapshot();

	Removed[0].1.remove("file:///b.ts");

	assert_ne!(Base, Cache::KeyOf(&Removed, Some(&Filter), 0, 0));
}

#[test]
fn cache_stores_gets_and_invalidates() {

	let Key = 0xDEAD_BEEF_u64;

	assert!(Cache::Get(Key).is_none());

	Cache::Put(Key, json!({ "ok":true }));

	assert_eq!(Cache::Get(Key), Some(json!({ "ok":true })));

	let GenerationBefore = Cache::Generation();

	Cache::Invalidate();

	assert!(Cache::Get(Key).is_none());

	assert_eq!(Cache::Generation(), GenerationBefore.wrapping_add(1));
}


use serde_json::{Value, json};

use Common::Contract::Diagnostic::DTO::MarkerData::DTOMarkerData as MarkerDataDTO;

use super::{Cache, Export, Filter, History, Suppression};

use bbtree::unsync::BBTreeMap;
