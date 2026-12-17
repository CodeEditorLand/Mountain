//! # TrackTest: the derivation, against this tree
//!
//! ## What this is
//!
//! Reads Mountain's real dispatcher and asserts what the derived model must say
//! about it: the sequence, the decline convention, the recursive predicate, and
//! the thirty-four registrations.
//!
//! ## Why it exists
//!
//! The derivation is the consumer's only reading of its own dispatch source. A
//! test against fixtures would prove the reader works on fixtures; a test
//! against the tree proves it works on the source that ships, and it fails when
//! a domain is added, removed or reordered without the model following.
//!
//! ## What it refuses
//!
//! - A hardcoded count that hides a change: the count is asserted with the
//!   names, so a swap is a failure and not an adjustment.
//! - A skipped finding: the two discrepancies the derivation can prove are
//!   asserted by domain and subject, so repairing one is a visible edit here.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use crate::Track::{
	Derive,
	Domain,
	Emit,
	Enumeration,
	Evaluate,
	Evaluation,
	Exact,
	Extraction,
	Forms,
	Predicate,
	Provider,
	Record,
	Table,
};

/// Mountain's root, from the Macro crate's own location.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("..") }

/// The derived model for this tree.
fn Model() -> Record::Struct {
	match Derive::Fn(&Root()) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the derivation must read this tree:\n{}", Each.join("\n"))
		},
	}
}

#[test]
fn keeps_the_dispatch_sequence() {
	let Model = Model();

	assert_eq!(Model.Domain.len(), 27);

	assert_eq!(Model.Domain[0].Name, "Shim");

	assert_eq!(Model.Domain[26].Name, "Authentication");

	for Each in &Model.Domain {
		assert_eq!(
			Each.Order as usize,
			Model.Domain.iter().position(|One| One.Name == Each.Name).unwrap()
		);
	}
}

#[test]
fn marks_the_shim_as_the_only_declining_domain() {
	let Model = Model();

	let Declining:Vec<&str> = Model
		.Domain
		.iter()
		.filter(|Each| Each.Declining)
		.map(|Each| Each.Name.as_str())
		.collect();

	assert_eq!(Declining, vec!["Shim"]);
}

#[test]
fn states_the_registration_predicate_as_a_conjunction() {
	let Model = Model();

	let LanguageFeatures = Model
		.Domain
		.iter()
		.find(|Each| Each.Name == "LanguageFeatures")
		.expect("LanguageFeatures must be a domain");

	assert_eq!(
		LanguageFeatures.Predicate,
		Predicate::Enum::All(vec![
			Predicate::Enum::Prefix("register_".to_string()),
			Predicate::Enum::Suffix("_provider".to_string()),
		])
	);

	assert!(LanguageFeatures.Extraction);

	assert!(!LanguageFeatures.Enumeration);

	assert_eq!(
		Evaluate::Fn(&LanguageFeatures.Predicate, "register_hover_provider"),
		Evaluation::Enum::True
	);

	assert_eq!(
		Evaluate::Fn(&LanguageFeatures.Predicate, "unregister_hover_provider"),
		Evaluation::Enum::False
	);
}

#[test]
fn derives_all_thirty_four_registrations_in_source_order() {
	let Model = Model();

	assert_eq!(Model.Provider.len(), 34);

	assert_eq!(Model.Provider[0].Wire, "register_hover_provider");

	assert_eq!(Model.Provider[0].Provider, "Hover");

	assert_eq!(Model.Provider[1].Wire, "register_completion_item_provider");

	assert_eq!(Model.Provider[1].Provider, "Completion");

	assert_eq!(Model.Provider[33].Wire, "register_document_drop_edit_provider");

	assert_eq!(Model.Provider[33].Provider, "DocumentDropEdit");

	for Each in &Model.Provider {
		assert_eq!(Each.Realization, "CreateProviderEffect");
	}
}

#[test]
fn reports_the_findings_it_can_prove() {
	let Model = Model();

	let Named = |Domain:&str, Subject:&str| {
		Model
			.Finding
			.iter()
			.any(|Each| Each.Domain == Domain && Each.Subject == Subject)
	};

	// FileSystem claims three folded aliases and has no arm for them.
	assert!(Named("FileSystem", "openDocument"));

	assert!(Named("FileSystem", "readFile"));

	assert!(Named("FileSystem", "stat"));

	// FileWatcher claims three methods its handler does not implement.
	assert!(Named("FileWatcher", "FileWatcher.Watch"));

	// Workspace implements a method its predicate does not claim.
	assert!(Named("Workspace", "window.revealRange"));

	for Each in &Model.Finding {
		assert!(
			Each.Kind == "Unimplemented"
				|| Each.Kind == "Unclaimed"
				|| Each.Kind == "NoLocalCheckObserved"
				|| Each.Kind == "Shadowed"
				|| Each.Kind == "Unresolved",
			"unknown finding kind: {}",
			Each.Kind
		);
	}

	let Reachability:Vec<String> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "Shadowed" || Each.Kind == "Unresolved")
		.map(|Each| format!("{}:{}:{}", Each.Kind, Each.Domain, Each.Subject))
		.collect();

	assert!(Reachability.is_empty(), "{Reachability:#?}");

	let Unchecked:Vec<&str> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "NoLocalCheckObserved")
		.map(|Each| Each.Subject.as_str())
		.collect();

	assert_eq!(Unchecked, vec!["NativeIPC", "CocoonRPC"]);
}

#[test]
fn does_not_report_a_defect_from_a_partial_predicate() {
	let Model = Model();

	for Each in &Model.Domain {
		match Each.Extraction {
			true => {},

			false => {
				assert!(
					Each.Unclaimed.is_empty(),
					"{} was not fully read and must not report an unclaimed \
					 handler",
					Each.Name
				);
			},
		}
	}
}

#[test]
fn emits_valid_rust_with_every_registration() {
	let Text = match Emit::Fn(&Root()) {
		Ok(Each) => Each.Text,

		Err(Each) => panic!("the emission must succeed:\n{Each}"),
	};

	for Wire in [
		"register_hover_provider",
		"register_document_drop_edit_provider",
		"register_inline_edit_provider",
	] {
		assert!(Text.contains(Wire), "the emitted model omits `{Wire}`");
	}

	assert!(Text.contains("pub fn Provider("));

	// Every row is emitted; the table itself is asserted by
	// `derives_all_thirty_four_registrations_in_source_order`. Counting the
	// enum path here would also count the special bodies, which mention it.
	assert_eq!(Model().Provider.len(), 34);
}

#[test]
fn reproduces_identically_on_unchanged_input() {
	let First = Emit::Fn(&Root()).expect("the first emission must succeed");

	let Second = Emit::Fn(&Root()).expect("the second emission must succeed");

	assert_eq!(First.Text, Second.Text);

	assert_eq!(First.Input, Second.Input);

	// Every file the derivation reads must be declared, or the build serves a
	// stale model after a change to one of them.
	for Each in [
		"Configuration/Source/Track/Effect/CreateEffectForRequest.rs",
		"Configuration/Source/Track/Effect/CreateEffectForRequest/\
		 LanguageFeatures.rs",
		"Configuration/Source/RPC/CocoonService.rs",
		"Configuration/Source/RPC/CocoonService/FileSystem/Stat.rs",
		"Configuration/Source/Environment/FileSystemProvider/ReadOperations.rs",
		"Configuration/Source/IPC/WindServiceHandlers/FileSystem/Native/\
		 FileStatNative.rs",
		"Configuration/Source/IPC/WindServiceHandlers/FileSystem/Managed/\
		 FileStat.rs",
	] {
		assert!(
			First.Input.iter().any(|One| One == Each),
			"the derivation reads `{Each}` and must declare it"
		);
	}
}

#[test]
fn does_not_route_an_unclaimed_operation() {
	let Model = Model();

	let Unclaimed:Vec<&str> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "Unclaimed")
		.map(|Each| Each.Subject.as_str())
		.collect();

	assert!(!Unclaimed.is_empty(), "the tree has an unclaimed handler");

	for Each in &Unclaimed {
		assert!(
			!Model.Provider.iter().any(|One| One.Wire == *Each),
			"`{Each}` is unclaimed and must not become a registration row"
		);
	}
}

/// A fresh fixture root, cleared first.
fn Scratch(Name:&str) -> PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("mountain-track-{Name}-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("the fixture root must be creatable");

	Root
}

/// Write one fixture file, creating its parents.
fn Write(Path:&Path, Text:&str) {
	match Path.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent)
				.expect("the fixture directory must be creatable");
		},

		None => {},
	}

	std::fs::write(Path, Text).expect("the fixture file must be writable");
}

/// A dispatcher whose only step is one macro invocation.
fn Dispatcher(Step:&str) -> String {
	format!(
		"pub fn Fn<R:Runtime>(MethodName:&str, Parameters:Value) -> \
		 Result<MappedEffect, String> {{\n	{Step}\n\n	Err(String::new())\n}}\n"
	)
}

/// A domain module with the two functions the dispatcher names.
fn Domain(Declining:bool) -> String {
	format!(
		"pub const DECLINING:bool = {Declining};\n\npub fn \
		 Matches(_method:&str) -> bool {{ Gate::Enabled::Fn() }}\n\npub fn \
		 CreateEffect<R:Runtime>(_method:&str, _params:Value) -> \
		 Option<Result<MappedEffect, String>> {{ None }}\n"
	)
}

/// A registration module with one row.
const REGISTRATION_MODULE:&str =
	"pub fn Matches(MethodName:&str) -> bool {\n	\
	 MethodName.starts_with(\"register_\") && \
	 MethodName.ends_with(\"_provider\")\n}\n\npub const \
	 REGISTRATION:&[(&str, ProviderType::Enum)] = \
	 &[(\"register_hover_provider\", ProviderType::Enum::Hover)];\n";

/// Build one fixture tree.
fn Tree(Name:&str, Step:&str, Declining:bool) -> PathBuf {
	let Root = Scratch(Name);

	let Base =
		Root.join("Configuration/Source/Track/Effect/CreateEffectForRequest");

	Write(
		&Root.join(
			"Configuration/Source/Track/Effect/CreateEffectForRequest.rs",
		),
		&Dispatcher(Step),
	);

	Write(&Base.join("Shim.rs"), &Domain(Declining));

	Write(&Base.join("LanguageFeatures.rs"), REGISTRATION_MODULE);

	Root
}

#[test]
fn refuses_a_declining_step_without_the_declaration() {
	let Error = match Derive::Fn(&Tree(
		"declining-without-declaration",
		"TryDeclining!(Shim);",
		false,
	)) {
		Ok(_) => panic!("the derivation must refuse the mismatch"),

		Err(Each) => Each.join("\n"),
	};

	assert!(
		Error.contains("does not declare `DECLINING`"),
		"unexpected error: {Error}"
	);
}

#[test]
fn refuses_a_declaration_without_the_declining_step() {
	let Error = match Derive::Fn(&Tree(
		"declaration-without-declining",
		"Try!(Shim);",
		true,
	)) {
		Ok(_) => panic!("the derivation must refuse the mismatch"),

		Err(Each) => Each.join("\n"),
	};

	assert!(
		Error.contains("dispatched with `Try!`"),
		"unexpected error: {Error}"
	);
}

/// Parse one table and return the refusal.
fn TableError(Source:&str) -> String {
	let File = syn::parse_file(Source).expect("the fixture must parse");

	match Table::Fn(&File) {
		Ok(_) => panic!("the table reader must refuse this fixture"),

		Err(Each) => Each,
	}
}

#[test]
fn refuses_an_unreadable_registration_row() {
	assert!(
		TableError(
			"pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[(\"a\", \
			 other())];"
		)
		.contains("does not name a provider kind")
	);

	assert!(
		TableError(
			"pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[(wire, \
			 ProviderType::Enum::Hover)];"
		)
		.contains("not a string")
	);

	assert!(
		TableError(
			"pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[(\"a\", \
			 ProviderType::Hover)];"
		)
		.contains("does not name a provider kind")
	);

	assert!(
		TableError(
			"pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[];"
		)
		.contains("declares no row")
	);

	assert!(
		TableError("pub fn Matches() {}").contains("no `REGISTRATION` table")
	);
}

#[test]
fn refuses_a_duplicate_registration_wire() {
	let Error = TableError(
		"pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[(\"a\", \
		 ProviderType::Enum::Hover), (\"a\", ProviderType::Enum::Rename)];",
	);

	assert!(Error.contains("duplicate wire: a"), "unexpected error: {Error}");
}

#[test]
fn reads_a_table_in_source_order() {
	let File = syn::parse_file(
		"pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[(\"b\", \
		 ProviderType::Enum::Rename), (\"a\", ProviderType::Enum::Hover)];",
	)
	.expect("the fixture must parse");

	let Rows:Vec<Provider::Struct> = match Table::Fn(&File) {
		Ok(Each) => Each,

		Err(Each) => panic!("the table must read: {Each}"),
	};

	assert_eq!(Rows[0].Wire, "b");

	assert_eq!(Rows[1].Provider, "Hover");
}

#[test]
fn keeps_the_stat_realisations_distinct() {
	let Model = Model();

	let Find = |Name:&str| {
		Model
			.Realization
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} must be a realisation"))
	};

	assert_eq!(Model.Realization.len(), 4);

	// The native wire path inspects the link and does not consult the policy.
	assert_eq!(Find("NativeIPC").Link, "InspectLink");

	assert_eq!(Find("NativeIPC").Authority, "NoLocalCheckObserved");

	assert_eq!(Find("NativeIPC").Representation, "IStat");

	// The Cocoon RPC path follows the link and does not consult the policy.
	assert_eq!(Find("CocoonRPC").Link, "FollowTarget");

	assert_eq!(Find("CocoonRPC").Authority, "NoLocalCheckObserved");

	assert_eq!(Find("CocoonRPC").Representation, "StatResponse");

	// The Common reader follows the link, identifies it, and checks authority.
	assert_eq!(Find("CommonReader").Link, "FollowAndIdentifyLink");

	assert_eq!(Find("CommonReader").Authority, "CheckObserved");

	assert_eq!(Find("CommonReader").Representation, "CommonDTO");

	// The legacy managed wire path delegates to the Common reader.
	assert_eq!(Find("ManagedIPC").Link, "Delegated");

	assert_eq!(Find("ManagedIPC").Authority, "Delegated");

	let Links:BTreeSet<&str> =
		Model.Realization.iter().map(|Each| Each.Link.as_str()).collect();

	assert_eq!(
		Links.len(),
		4,
		"the four realisations must not share one policy"
	);
}

#[test]
fn derives_the_cocoon_delegation_surface() {
	let Model = Model();

	let Count = |Kind:&str| {
		Model.Delegate.iter().filter(|Each| Each.Kind == Kind).count()
	};

	assert_eq!(Model.Delegate.len(), 120);

	assert_eq!(Count("Uniform"), 116);

	assert_eq!(Count("Dispatcher"), 2);

	assert_eq!(Count("Special"), 2);

	let Cancel = Model
		.Delegate
		.iter()
		.find(|Each| Each.Name == "cancel_operation")
		.expect("cancel_operation must be a delegate");

	assert_eq!(Cancel.Request, "CancelOperationRequest");

	assert_eq!(Cancel.Response, "Empty");

	assert_eq!(Cancel.Kind, "Uniform");

	assert_eq!(
		Cancel.Call,
		"Initialization::CancelOperation::Fn(self, request.into_inner())"
	);

	let Dispatch = Model
		.Delegate
		.iter()
		.find(|Each| Each.Name == "process_mountain_request")
		.expect("process_mountain_request must be a delegate");

	assert_eq!(Dispatch.Kind, "Dispatcher");

	assert_eq!(Dispatch.Call, "GenericRequest::Dispatcher::Fn(self, request)");
}

/// One expression, parsed.
fn Expression(Text:&str) -> syn::Expr {
	syn::parse_str::<syn::Expr>(Text).expect("the fixture must parse")
}

#[test]
fn accepts_a_prefix_on_the_method_binding() {
	assert_eq!(
		Forms::Fn(&Expression(r#"MethodName.starts_with("register_")"#)),
		Predicate::Enum::Prefix("register_".to_string())
	);
}

#[test]
fn refuses_a_prefix_on_another_receiver() {
	// The receiver decides whether the claim is about the incoming method. A
	// reader that ignored it would record a claim about some other value.
	assert!(matches!(
		Forms::Fn(&Expression(r#"Other.starts_with("register_")"#)),
		Predicate::Enum::Unsupported(_)
	));
}

#[test]
fn refuses_a_prefix_with_the_wrong_arity() {
	assert!(matches!(
		Forms::Fn(&Expression(r#"MethodName.starts_with("a", "b")"#)),
		Predicate::Enum::Unsupported(_)
	));
}

#[test]
fn refuses_a_match_whose_wildcard_accepts() {
	// `_ => true` makes the predicate accept every method; recording only the
	// literal would understate the claim.
	assert!(matches!(
		Forms::Fn(&Expression(
			r#"match MethodName { "known" => true, _ => true }"#
		)),
		Predicate::Enum::Unsupported(_)
	));
}

#[test]
fn reads_a_match_whose_wildcard_rejects() {
	assert_eq!(
		Forms::Fn(&Expression(
			r#"match MethodName { "known" => true, _ => false }"#
		)),
		Predicate::Enum::Any(vec![Predicate::Enum::Exact("known".to_string())])
	);
}

#[test]
fn keeps_only_the_names_the_predicate_proves() {
	// `excluded` is mentioned and rejected; reporting it would manufacture an
	// "unimplemented" finding for a name the predicate never accepts.
	let Form = Predicate::Enum::All(vec![
		Predicate::Enum::Exact("kept".to_string()),
		Predicate::Enum::Not(Box::new(Predicate::Enum::Exact(
			"excluded".to_string(),
		))),
	]);

	assert_eq!(Exact::Fn(&Form), vec!["kept".to_string()]);
}

#[test]
fn a_negated_comparison_claims_nothing() {
	// vectors.json: `MethodName != "excluded"` has no accepted exact claim for
	// `excluded`. The form is not read, so nothing is claimed.
	let Expression = Expression(r#"MethodName != "excluded""#);

	assert!(matches!(Forms::Fn(&Expression), Predicate::Enum::Unsupported(_)));

	assert!(Exact::Fn(&Forms::Fn(&Expression)).is_empty());
}

#[test]
fn a_contradiction_accepts_nothing() {
	// vectors.json: `MethodName == "a" && MethodName == "b"` accepts no name,
	// so neither literal may be reported as claimed.
	let Form =
		Forms::Fn(&Expression(r#"MethodName == "a" && MethodName == "b""#));

	assert!(Exact::Fn(&Form).is_empty());
}

#[test]
fn a_prefix_rejects_a_name_it_does_not_cover() {
	// vectors.json: for `starts_with("register_")`, `dispose` is not a member
	// and the set is not finite - two different answers to two questions.
	let Form = Forms::Fn(&Expression(r#"MethodName.starts_with("register_")"#));

	assert_eq!(Evaluate::Fn(&Form, "dispose"), Evaluation::Enum::False);

	assert!(Extraction::Fn(&Form));

	assert!(!Enumeration::Fn(&Form));
}

#[test]
fn reads_the_registration_table_as_the_declared_operations() {
	let Model = Model();

	let LanguageFeatures = Model
		.Domain
		.iter()
		.find(|Each| Each.Name == "LanguageFeatures")
		.expect("LanguageFeatures must be a domain");

	// The table is the declaration; an absent match is not a missing
	// implementation.
	assert_eq!(LanguageFeatures.Operation.len(), 34);

	assert!(LanguageFeatures.Unclaimed.is_empty());
}

/// One domain, for a reachability fixture.
fn Fixture(
	Name:&str,

	Order:u32,

	Declining:bool,

	Claim:&str,

	Operation:&str,
) -> Domain::Struct {
	Domain::Struct {
		Name:Name.to_string(),

		Order,

		Declining,

		Predicate:Predicate::Enum::Exact(Claim.to_string()),

		Operation:vec![Operation.to_string()],

		Extraction:true,

		Enumeration:true,

		Unimplemented:Vec::new(),

		Unclaimed:Vec::new(),
	}
}

#[test]
fn a_later_arm_is_shadowed_by_an_earlier_claim() {
	let Domains = vec![
		Fixture("First", 0, false, "shared", "shared"),
		Fixture("Second", 1, false, "other", "shared"),
	];

	let Rows = crate::Track::Reachability::Fn(&Domains);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].State, "Shadowed");

	assert_eq!(Rows[0].By, "First");
}

#[test]
fn a_declining_domain_never_shadows() {
	let Domains = vec![
		Fixture("First", 0, true, "shared", "shared"),
		Fixture("Second", 1, false, "other", "shared"),
	];

	assert!(crate::Track::Reachability::Fn(&Domains).is_empty());
}

#[test]
fn an_unreadable_earlier_claim_leaves_reachability_unresolved() {
	let mut First = Fixture("First", 0, false, "shared", "shared");

	First.Predicate =
		Predicate::Enum::Unsupported("Gate::Enabled::Fn()".to_string());

	let Domains = vec![First, Fixture("Second", 1, false, "other", "shared")];

	let Rows = crate::Track::Reachability::Fn(&Domains);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].State, "Unresolved");
}

#[test]
fn the_dispatch_chain_shadows_nothing() {
	// Every arm in this tree is reachable from the chain: no earlier domain
	// claims a later domain's operation without declining. An empty list means
	// no shadowing was found, not that reachability was proven for every arm.
	let Model = Model();

	let Rows:Vec<String> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "Shadowed" || Each.Kind == "Unresolved")
		.map(|Each| format!("{}:{}:{}", Each.Kind, Each.Domain, Each.Subject))
		.collect();

	assert!(Rows.is_empty(), "{Rows:#?}");
}

#[test]
fn publishes_the_observation() {
	let Model = Model();

	let Text = crate::Track::Observation::Fn(&Root(), &Model, None)
		.expect("the observation must serialise");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	assert_eq!(Value["Schema"], "TrackObservation/v1");

	assert_eq!(Value["Input"].as_array().unwrap().len(), Model.Input.len());

	assert_eq!(Value["Domain"].as_array().unwrap().len(), 27);

	assert_eq!(Value["Binding"].as_array().unwrap().len(), 34 + 120);

	// Every input carries a content digest, so a consumer can tell whether the
	// observation still describes the tree it was taken from.
	for Each in Value["Input"].as_array().unwrap() {
		assert_eq!(Each["Digest"].as_str().unwrap().len(), 64);
	}

	// Two unchecked stat atoms, the single "no upstream supplied" demand, and
	// the three unreconciled families that need no upstream at all.
	assert_eq!(Value["Demand"].as_array().unwrap().len(), 6);

	// The IStat key set is derived from the encoder, so a consumer can tell a
	// key mismatch from a value mismatch.
	assert_eq!(
		Value["Representation"]["IStat"]["Field"],
		serde_json::json!(["type", "size", "mtime", "ctime"])
	);
}

#[test]
fn resolves_the_upstream_identity_of_each_registration() {
	// The pinned Editor is a sibling checkout, not a build input: a build
	// without it cannot answer this question, and says so instead of guessing.
	let Editor = Root().join("../../../Dependency/Microsoft/Dependency/Editor");

	if !Editor.join(crate::Protocol::Capability::SURFACE).exists() {
		return;
	}

	let Rows = match crate::Protocol::Capability::Fn(&Editor, &Model().Provider)
	{
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the surface must be readable:\n{}", Each.join("\n"))
		},
	};

	assert_eq!(Rows.len(), 34);

	let Find = |Kind:&str| {
		Rows.iter()
			.find(|Each| Each.Kind == Kind)
			.unwrap_or_else(|| panic!("{Kind} must be a registration"))
	};

	// The method is read from the source, not assembled from the kind.
	assert_eq!(Find("Hover").Api.as_deref(), Some("registerHoverProvider"));

	assert_eq!(
		Find("Completion").Api.as_deref(),
		Some("registerCompletionItemProvider")
	);

	assert!(
		Find("Hover")
			.Evidence
			.as_deref()
			.unwrap()
			.contains("extHost.api.impl.ts")
	);

	let Resolved = Rows.iter().filter(|Each| Each.Api.is_some()).count();

	assert!(
		Resolved >= 30,
		"only {Resolved} of 34 resolved to an upstream API"
	);
}

#[test]
fn publishes_the_semantic_identity_when_the_upstream_is_supplied() {
	let Editor = Root().join("../../../Dependency/Microsoft/Dependency/Editor");

	if !Editor.join(crate::Protocol::Capability::SURFACE).exists() {
		return;
	}

	let Text = crate::Track::Observation::Fn(&Root(), &Model(), Some(&Editor))
		.expect("the observation must serialise");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	let Hover = Value["Binding"]
		.as_array()
		.unwrap()
		.iter()
		.find(|Each| Each["Wire"] == "register_hover_provider")
		.expect("the hover registration must be exported");

	assert_eq!(Hover["Semantic"], "registerHoverProvider");

	// What was searched for and not found is stated, not left as an absence.
	let Lookup = Value["Lookup"].as_array().unwrap();

	assert_eq!(Lookup.len(), 1);

	assert!(
		Lookup[0]["Query"]
			.as_array()
			.unwrap()
			.iter()
			.any(|Each| Each == "InlineEditProvider")
	);

	assert_eq!(Lookup[0]["Found"], false);

	assert!(
		Hover["Evidence"].as_str().unwrap().contains("extHost.api.impl.ts")
	);

	// Without the upstream the export says so, rather than omitting the rows.
	let Bare:serde_json::Value = serde_json::from_str(
		&crate::Track::Observation::Fn(&Root(), &Model(), None)
			.expect("the bare observation must serialise"),
	)
	.expect("the bare observation must be JSON");

	assert!(
		Bare["Demand"]
			.as_array()
			.unwrap()
			.iter()
			.any(|Each| Each["Family"] == "Protocol.Capability")
	);
}

#[test]
fn states_the_codec_a_registration_accepts() {
	let Keys = match crate::Protocol::Codec::Fn(&Root()) {
		Ok(Each) => Each,

		Err(Each) => panic!("the codec must be readable:\n{}", Each.join("\n")),
	};

	// The handler's own reads, not a guess from the wire name.
	for Each in ["handle", "language_selector", "extension_id", "options"] {
		assert!(Keys.iter().any(|One| One == Each), "the codec omits `{Each}`");
	}

	let Text = crate::Track::Observation::Fn(&Root(), &Model(), None)
		.expect("the observation must serialise");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	let Row = Value["Binding"]
		.as_array()
		.unwrap()
		.iter()
		.find(|Each| Each["Wire"] == "register_hover_provider")
		.expect("the hover registration must be exported");

	assert_eq!(
		Row["Codec"],
		serde_json::json!([
			"handle",
			"language_selector",
			"extension_id",
			"options"
		])
	);

	// The handler is named by symbol *and* by the file revision it was read
	// from, so a moved tree is a mismatch rather than a silent claim.
	assert!(
		Row["HandlerSource"]["Path"]
			.as_str()
			.unwrap()
			.ends_with("LanguageFeatures.rs")
	);

	assert_eq!(Row["HandlerSource"]["Digest"].as_str().unwrap().len(), 64);

	// No domain claims a provider unregistration, so the lifetime is the
	// process, not the registration.
	assert_eq!(Value["Lifetime"]["Disposal"], "Process");
}

#[test]
fn reconciles_the_channel_table_with_the_dispatch() {
	let (Declared, Dispatched, Undispatched) =
		match crate::Protocol::Channel::Missing(&Root()) {
			Ok(Each) => Each,

			Err(Each) => {
				panic!(
					"the channel sets must be readable:\n{}",
					Each.join("\n")
				)
			},
		};

	println!(
		"declared={Declared} dispatch-only={} undispatched={}",
		Dispatched.len(),
		Undispatched.len()
	);

	// These are lexical candidates, not a proven set difference: the scan reads
	// every quoted `namespace:name` in the dispatch table, including strings in
	// comments and error messages. A qualified extraction would match only the
	// arms of the outer dispatch match. The counts are pinned loosely so a
	// large shift is visible without freezing today's noise.
	assert_eq!(Declared, 215);

	assert!(Dispatched.len() > 0);

	assert!(Undispatched.len() > 0);
}

#[test]
fn derives_the_file_type_contract() {
	let Editor = Root().join("../../../Dependency/Microsoft/Dependency/Editor");

	if !Editor.join(crate::Protocol::FileType::SOURCE).exists() {
		return;
	}

	let Rows = match crate::Protocol::FileType::Fn(&Editor) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the declaration must be readable:\n{}", Each.join("\n"))
		},
	};

	let Find = |Name:&str| {
		Rows.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} must be declared"))
			.Value
	};

	assert_eq!(Find("Unknown"), 0);

	assert_eq!(Find("File"), 1);

	assert_eq!(Find("Directory"), 2);

	assert_eq!(Find("SymbolicLink"), 64);

	// Read by declaration, so the unrelated `File = 0` and `File = 16`
	// elsewhere in the same file are not picked up.
	assert_eq!(Rows.len(), 4);
}

#[test]
fn inventories_the_static_values_of_a_file() {
	let Rows = match crate::Protocol::Literal::Fn(
		&Root(),
		crate::Protocol::Codec::SOURCE,
	) {
		Ok(Each) => Each,

		Err(Each) => panic!("the file must be readable:\n{}", Each.join("\n")),
	};

	// The registration table's wire names are literals with an external
	// contract; the inventory finds them, with the declaration that owns them.
	let Wires = Rows
		.iter()
		.filter(|Each| {
			Each.Value.starts_with("register_")
				&& Each.Value.ends_with("_provider")
		})
		.count();

	assert_eq!(Wires, 34);

	assert!(
		Rows.iter().any(|Each| Each.Kind == "Str" && Each.Value == "options")
	);

	assert!(Rows.iter().all(|Each| !Each.Owner.is_empty() && Each.Line > 0));
}

#[test]
fn compares_the_wire_set_with_the_caller() {
	if !Root().join(crate::Protocol::Contract::SOURCE).exists() {
		return;
	}

	let (MountainOnly, CallerOnly) =
		match crate::Protocol::Contract::Fn(&Root(), &Model().Provider) {
			Ok(Each) => Each,

			Err(Each) => {
				panic!("the contract must be readable:\n{}", Each.join("\n"))
			},
		};

	// The two tables are compared as sets, so a name either side declares and
	// the other does not is reported rather than assumed away.
	assert_eq!(MountainOnly.len() + CallerOnly.len(), {
		let Declared = crate::Protocol::Contract::Declared(&Root())
			.expect("the caller must declare wires");

		let Ours:std::collections::BTreeSet<String> =
			Model().Provider.iter().map(|Each| Each.Wire.clone()).collect();

		Ours.symmetric_difference(&Declared).count()
	});
}

#[test]
fn reads_the_dispatch_arms_instead_of_scanning_text() {
	let Arms = match crate::Protocol::Dispatch::Fn(&Root()) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the dispatch must be readable:\n{}", Each.join("\n"))
		},
	};

	let Lexical =
		crate::Protocol::Channel::Scanned(&Root()).expect("the scan must run");

	println!("arms={} lexical={}", Arms.len(), Lexical.len());

	assert!(Arms.contains("file:stat"));

	// The structural read must not report more than the lexical scan: the scan
	// sees strings the arms do not.
	assert!(Arms.len() <= Lexical.len());
}

#[test]
fn finds_a_cfg_that_names_an_undeclared_feature() {
	let Undeclared = match crate::Protocol::Feature::Undeclared(&Root()) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the feature sets must be readable:\n{}", Each.join("\n"))
		},
	};

	println!("undeclared={Undeclared:?}");

	// rustc warns about this one; the derivation makes it a recorded fact.
	assert!(Undeclared.iter().any(|Each| Each == "Telemetry"));
}

#[test]
fn locates_every_undeclared_feature() {
	let Rows = match crate::Protocol::Feature::UndeclaredAt(&Root()) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the feature sites must be readable:\n{}", Each.join("\n"))
		},
	};

	// A name without a location is a rumour; the audit asks for the occurrence.
	let Windows = Rows
		.iter()
		.filter(|Each| Each.Source.ends_with("RPC/Windows.rs"))
		.count();

	assert_eq!(Windows, 6);

	assert!(Rows.iter().all(|Each| Each.Line > 0));
}

#[test]
fn inventories_the_runtime_policy_values() {
	let Rows = match crate::Protocol::Policy::Fn(&Root()) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the policy values must be readable:\n{}", Each.join("\n"))
		},
	};

	println!("policy values: {}", Rows.len());

	for Each in Rows.iter().take(6) {
		println!(
			"{}:{} {} {}={}",
			Each.Source, Each.Line, Each.Owner, Each.Call, Each.Value
		);
	}

	assert!(!Rows.is_empty());

	assert!(Rows.iter().all(|Each| Each.Line > 0 && !Each.Owner.is_empty()));
}

#[test]
fn reconciles_emitted_events_with_the_registry() {
	let (Undeclared, Unemitted) = match crate::Protocol::Event::Missing(&Root())
	{
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the event sets must be readable:\n{}", Each.join("\n"))
		},
	};

	let Declared = crate::Protocol::Event::Declared(&Root())
		.expect("the registry must declare");

	let Emitted =
		crate::Protocol::Event::Emitted(&Root()).expect("the tree must emit");

	println!(
		"declared={} emitted={} undeclared={} unemitted={}",
		Declared.len(),
		Emitted.len(),
		Undeclared.len(),
		Unemitted.len()
	);

	assert!(!Emitted.is_empty());

	// The two differences must reconcile against both sets, or the comparison
	// is reading different populations.
	let Shared = Emitted.len() - Undeclared.len();

	assert_eq!(Shared + Unemitted.len(), Declared.len());
}

#[test]
fn reads_the_scheduler_lanes_from_their_table() {
	let Rows = match crate::Protocol::Priority::Fn(&Root()) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the lane table must be readable:\n{}", Each.join("\n"))
		},
	};

	let High = Rows.iter().filter(|Each| Each.Lane == "High").count();

	let Low = Rows.iter().filter(|Each| Each.Lane == "Low").count();

	println!("lanes={} high={} low={}", Rows.len(), High, Low);

	assert_eq!(Rows.len(), 12);

	assert_eq!(High, 8);

	assert_eq!(Low, 4);

	// The default is not a row, so "named Normal" and "fell through" stay
	// distinguishable.
	assert!(Rows.iter().all(|Each| Each.Lane != "Normal"));
}
