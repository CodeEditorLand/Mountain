//! # TrackTest: the derivation, against this tree
//!
//! ## Contract
//!
//! - Suite over `Track::Derive` and its readers against Mountain's real tree:
//!   asserts the 29-domain dispatch sequence, Shim as the only declining
//!   domain, the `LanguageFeatures` registration predicate, the claims-derived
//!   predicates read from `Generated/Rest/EffectClaims.rs`, the 37 provider
//!   rows in source order, the proven findings, emitted Rust determinism and
//!   input list, the observation export, upstream capability and codec binding,
//!   stat realisations, Cocoon delegation surface, reachability, predicate
//!   forms and exact extraction, plus fixture refusals for declining mismatches
//!   and malformed registration or claim rows.
//! - `MUST` fail when the tree's dispatch source changes shape without the
//!   derived model following: counts are asserted with names and order
//!   (mechanism: `assert_eq!` on derived fields).
//! - `MUST` assert the proven findings by domain and subject, so repairing one
//!   is a visible edit here (mechanism: `Named` assertions on `Model.Finding`).
//! - Refuses a derivation that reads a file it does not declare by asserting
//!   the input list contains each source (mechanism: `assert!` on
//!   `First.Input`).
//!
//! ## Limits
//!
//! - Whole-tree assertions depend on the current tree; a domain, wire or
//!   finding added, removed or reordered fails the suite by design.
//! - Capability, file-type, contract and semantic-identity tests return early
//!   when the pinned Editor checkout or caller contract source is absent.
//! - The channel reconciliation pins a declared count and treats dispatch names
//!   as structurally extracted literal and vocabulary-constant arms, not a
//!   proven set difference.
//!
//! Test harness: the test functions share `Root`, `Model`, `Scratch`, `Write`,
//! `Dispatcher`, `Domain`, `Tree`, `TableError`, `ClaimTable`, `ClaimError`,
//! `Expression` and `Fixture`; splitting the suite would disturb the tree-wide
//! assertions and fixtures.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use crate::Track::{
	Claims,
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

/// Mountain's root, from the Lower crate's own location.
fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("..") }

/// The derived model for this tree.
fn Model() -> Record::Struct {
	M!(Take_Ok(Derive::Fn(&Root()), Each, Each, {
		panic!("the derivation must read this tree:\n{}", Each.join("\n"))
	}))
}

/// Asserts 29 domains in order, Shim first, SCM after Debug, MainThread last,
/// and `Order` equal to position.
#[test]
fn keeps_the_dispatch_sequence() {
	let Model = Model();

	assert_eq!(Model.Domain.len(), 29);

	assert_eq!(Model.Domain[0].Name, "Shim");

	assert_eq!(Model.Domain[19].Name, "SCM");

	assert_eq!(Model.Domain[27].Name, "Authentication");

	assert_eq!(Model.Domain[28].Name, "MainThread");

	for Each in &Model.Domain {
		assert_eq!(
			Each.Order as usize,
			Model.Domain.iter().position(|One| One.Name == Each.Name).unwrap()
		);
	}
}

/// Asserts `Shim` is the only domain with `Declining` true.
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

/// Asserts `LanguageFeatures` matches `register_*_provider` as
/// `All(Prefix, Suffix)`, extracts it and cannot enumerate it.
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

/// Asserts 37 provider rows in source order, first Hover, last
/// DocumentDropEdit, all realised by `CreateProviderEffect`.
#[test]
fn derives_all_thirty_seven_registrations_in_source_order() {
	let Model = Model();

	assert_eq!(Model.Provider.len(), 37);

	assert_eq!(Model.Provider[0].Wire, "register_hover_provider");

	assert_eq!(Model.Provider[0].Provider, "Hover");

	assert_eq!(Model.Provider[1].Wire, "register_completion_item_provider");

	assert_eq!(Model.Provider[1].Provider, "Completion");

	assert_eq!(Model.Provider[36].Wire, "register_document_drop_edit_provider");

	assert_eq!(Model.Provider[36].Provider, "DocumentDropEdit");

	for Each in &Model.Provider {
		assert_eq!(Each.Realization, "CreateProviderEffect");
	}
}

/// Asserts the named findings, the closed finding-kind set, no shadowing and
/// the two unchecked stat atoms.
#[test]
fn reports_the_findings_it_can_prove() {
	let Model = Model();

	let Named = |Domain:&str, Subject:&str| {
		Model
			.Finding
			.iter()
			.any(|Each| Each.Domain == Domain && Each.Subject == Subject)
	};

	// FileSystem's claims now include the three folded aliases and every one
	// of them has a handler arm; the former `Unimplemented` findings are gone.
	assert!(!Named("FileSystem", "openDocument"));

	assert!(!Named("FileSystem", "readFile"));

	assert!(!Named("FileSystem", "stat"));

	// FileWatcher's claims (`Watch`, `Unwatch`, `WatchStatus`, `Register`,
	// `Unregister`, `watch`, `unwatch`) are all handled by the domain; the
	// former gap removed its `Unimplemented` findings.
	assert!(!Named("FileWatcher", "FileWatcher.Watch"));

	// Workspace's predicate now claims `window.revealRange`, so its handler is
	// no longer unclaimed.
	assert!(!Named("Workspace", "window.revealRange"));

	// Handlers whose names no claims-table predicate accepts remain the
	// `Unclaimed` findings.
	assert!(Named("Terminal", "setEnvironmentVariableCollection"));

	assert!(Named("StatusBar", "setStatusBarText"));

	assert!(Named("WindowUI", "dispose"));

	assert!(Named("WindowUI", "show"));

	// SCM's claims now include `git.openChange` and `git.openFile`, so neither
	// is reported as an unclaimed handler.
	assert!(!Named("SCM", "git.openChange"));

	assert!(!Named("SCM", "git.openFile"));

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

/// Asserts a domain whose predicate was not fully extracted reports no
/// unclaimed handler.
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

/// Asserts emitted Rust contains the chosen wires and `pub fn Provider(` and
/// the model still has 37 rows.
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
	// `derives_all_thirty_seven_registrations_in_source_order`. Counting the
	// enum path here would also count the special bodies, which mention it.
	assert_eq!(Model().Provider.len(), 37);
}

/// Asserts two emissions produce the same text and input list, and the input
/// list includes every declared source.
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
		"Configuration/Generated/Rest/EffectClaims.rs",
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

/// Asserts every unclaimed handler is absent from the provider table.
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
const REGISTRATION_MODULE:&str = "pub fn Matches(MethodName:&str) -> bool {\n	\
	 MethodName.starts_with(\"register_\") && \
	 MethodName.ends_with(\"_provider\")\n}\n\npub const \
	 REGISTRATION:&[(&str, ProviderType::Enum)] = \
	 &[(\"register_hover_provider\", ProviderType::Enum::Hover)];\n";

/// The minimal effect-claim table a fixture tree needs to derive.
const CLAIMS_MODULE:&str = "pub const Rows:&[(&str, &str, &str)] = \
	 &[(\"Shim\", \"*\", \"Gate\")];\n";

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

	Write(
		&Root.join("Configuration/Generated/Rest/EffectClaims.rs"),
		CLAIMS_MODULE,
	);

	Root
}

/// Asserts `TryDeclining!` on a module without `DECLINING` fails the
/// derivation.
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

/// Asserts `DECLINING` on a module dispatched with `Try!` fails the derivation.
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

/// Asserts malformed registration rows, an empty table and a missing table are
/// refused.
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

/// Asserts a duplicated wire is refused.
#[test]
fn refuses_a_duplicate_registration_wire() {
	let Error = TableError(
		"pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[(\"a\", \
		 ProviderType::Enum::Hover), (\"a\", ProviderType::Enum::Rename)];",
	);

	assert!(Error.contains("duplicate wire: a"), "unexpected error: {Error}");
}

/// Asserts table rows keep their source order.
#[test]
fn reads_a_table_in_source_order() {
	let File = syn::parse_file(
		"pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[(\"b\", \
		 ProviderType::Enum::Rename), (\"a\", ProviderType::Enum::Hover)];",
	)
	.expect("the fixture must parse");

	let Rows:Vec<Provider::Struct> = M!(Take_Ok(
		Table::Fn(&File),
		Each,
		Each,
		panic!("the table must read: {Each}")
	));

	assert_eq!(Rows[0].Wire, "b");

	assert_eq!(Rows[1].Provider, "Hover");
}

/// Parses one claim table.
fn ClaimTable(Source:&str) -> Claims::Table {
	let File = syn::parse_file(Source).expect("the fixture must parse");

	Claims::Fn(&File).expect("the claim table must read")
}

/// Asserts claim rows group by domain in source order.
#[test]
fn reads_the_effect_claim_table() {
	let Table = ClaimTable(
		"pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"one\", \"Exact\"), \
		 (\"A\", \"pre\", \"Prefix\"), (\"B\", \"suf\", \"Suffix\"), \
		 (\"B\", \"*\", \"Gate\")];",
	);

	assert_eq!(
		Table.get("A").unwrap(),
		&vec![
			("one".to_string(), "Exact".to_string()),
			("pre".to_string(), "Prefix".to_string()),
		]
	);

	assert_eq!(
		Table.get("B").unwrap(),
		&vec![
			("suf".to_string(), "Suffix".to_string()),
			("*".to_string(), "Gate".to_string()),
		]
	);
}

/// Returns the refusal for one malformed claim table.
fn ClaimError(Source:&str) -> String {
	let File = syn::parse_file(Source).expect("the fixture must parse");

	match Claims::Fn(&File) {
		Ok(_) => panic!("the claim reader must refuse this fixture"),

		Err(Each) => Each,
	}
}

/// Asserts malformed claim rows, unknown kinds, duplicates and a missing table
/// are refused.
#[test]
fn refuses_an_unreadable_claim_row() {
	assert!(
		ClaimError(
			"pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"m\", \
			 \"Bogus\")];"
		)
		.contains("unknown claim kind")
	);

	assert!(
		ClaimError(
			"pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"m\", \
			 \"Exact\"), (\"A\", \"m\", \"Exact\")];"
		)
		.contains("duplicate claim row")
	);

	assert!(
		ClaimError("pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"m\")];")
			.contains("not a triple")
	);

	assert!(
		ClaimError("pub fn Matches() {}").contains("no `Rows` claim table")
	);
}

/// Asserts `EffectClaims::Claims` becomes `Any` of the domain's exact claims,
/// `EffectClaims::Matches` reads every claim kind, and a `Gate` claim is
/// unreadable rather than a wildcard.
#[test]
fn reads_effect_claim_calls_through_the_table() {
	let Table = ClaimTable(
		"pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"one\", \"Exact\"), \
		 (\"A\", \"two\", \"Exact\"), (\"B\", \"pre\", \"Prefix\"), \
		 (\"B\", \"suf\", \"Suffix\"), (\"B\", \"exact\", \"Exact\"), \
		 (\"C\", \"*\", \"Gate\")];",
	);

	assert_eq!(
		Forms::With(
			&Expression(
				r#"crate::EffectClaims::Claims("A").contains(&MethodName)"#
			),
			&Table,
		),
		Predicate::Enum::Any(vec![
			Predicate::Enum::Exact("one".to_string()),
			Predicate::Enum::Exact("two".to_string()),
		])
	);

	assert_eq!(
		Forms::With(
			&Expression(r#"crate::EffectClaims::Matches("B", MethodName)"#),
			&Table,
		),
		Predicate::Enum::Any(vec![
			Predicate::Enum::Prefix("pre".to_string()),
			Predicate::Enum::Suffix("suf".to_string()),
			Predicate::Enum::Exact("exact".to_string()),
		])
	);

	// `Claims` is the exact-method lookup; the prefix row is not part of it.
	assert_eq!(
		Forms::With(
			&Expression(
				r#"crate::EffectClaims::Claims("B").contains(&MethodName)"#
			),
			&Table,
		),
		Predicate::Enum::Any(vec![Predicate::Enum::Exact("exact".to_string())])
	);

	assert!(matches!(
		Forms::With(
			&Expression(r#"crate::EffectClaims::Matches("C", MethodName)"#),
			&Table,
		),
		Predicate::Enum::Unsupported(_)
	));
}

/// Asserts four stat realisations with distinct link policies, authority
/// checks and representations.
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

	let Links:BBTreeSet<&str> =
		Model.Realization.iter().map(|Each| Each.Link.as_str()).collect();

	assert_eq!(
		Links.len(),
		4,
		"the four realisations must not share one policy"
	);
}

/// Asserts 4 delegates: 1 Uniform, 2 Dispatcher, 1 Special, with the named
/// calls.
#[test]
fn derives_the_cocoon_delegation_surface() {
	let Model = Model();

	let Count = |Kind:&str| {
		Model.Delegate.iter().filter(|Each| Each.Kind == Kind).count()
	};

	assert_eq!(Model.Delegate.len(), 4);

	assert_eq!(Count("Uniform"), 1);

	assert_eq!(Count("Dispatcher"), 2);

	assert_eq!(Count("Special"), 1);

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

	let Notification = Model
		.Delegate
		.iter()
		.find(|Each| Each.Name == "send_mountain_notification")
		.expect("send_mountain_notification must be a delegate");

	assert_eq!(Notification.Kind, "Dispatcher");

	assert_eq!(
		Notification.Call,
		"GenericNotification::Dispatcher::Fn(self, request)"
	);

	let Channel = Model
		.Delegate
		.iter()
		.find(|Each| Each.Name == "open_channel_from_mountain")
		.expect("open_channel_from_mountain must be a delegate");

	assert_eq!(Channel.Kind, "Special");
}

/// One expression, parsed.
fn Expression(Text:&str) -> syn::Expr {
	syn::parse_str::<syn::Expr>(Text).expect("the fixture must parse")
}

/// Asserts `MethodName.starts_with` becomes `Prefix`.
#[test]
fn accepts_a_prefix_on_the_method_binding() {
	assert_eq!(
		Forms::Fn(&Expression(r#"MethodName.starts_with("register_")"#)),
		Predicate::Enum::Prefix("register_".to_string())
	);
}

/// Asserts a prefix on a receiver other than `MethodName` is `Unsupported`.
#[test]
fn refuses_a_prefix_on_another_receiver() {
	// The receiver decides whether the claim is about the incoming method. A
	// reader that ignored it would record a claim about some other value.
	assert!(matches!(
		Forms::Fn(&Expression(r#"Other.starts_with("register_")"#)),
		Predicate::Enum::Unsupported(_)
	));
}

/// Asserts a prefix call with two arguments is `Unsupported`.
#[test]
fn refuses_a_prefix_with_the_wrong_arity() {
	assert!(matches!(
		Forms::Fn(&Expression(r#"MethodName.starts_with("a", "b")"#)),
		Predicate::Enum::Unsupported(_)
	));
}

/// Asserts a match whose `_` arm returns `true` is `Unsupported`.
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

/// Asserts a match whose `_` arm returns `false` becomes `Any` of its
/// literals.
#[test]
fn reads_a_match_whose_wildcard_rejects() {
	assert_eq!(
		Forms::Fn(&Expression(
			r#"match MethodName { "known" => true, _ => false }"#
		)),
		Predicate::Enum::Any(vec![Predicate::Enum::Exact("known".to_string())])
	);
}

/// Asserts `Exact` drops a name rejected by a `Not` conjunct.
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

/// Asserts `!=` is `Unsupported` and claims no exact name.
#[test]
fn a_negated_comparison_claims_nothing() {
	// `MethodName != "excluded"` has no accepted exact claim for `excluded`.
	// The form is not read, so nothing is claimed.
	let Expression = Expression(r#"MethodName != "excluded""#);

	assert!(matches!(Forms::Fn(&Expression), Predicate::Enum::Unsupported(_)));

	assert!(Exact::Fn(&Forms::Fn(&Expression)).is_empty());
}

/// Asserts a contradictory conjunction claims no exact name.
#[test]
fn a_contradiction_accepts_nothing() {
	// `MethodName == "a" && MethodName == "b"` accepts no name, so neither
	// literal may be reported as claimed.

	assert!(
		Exact::Fn(&Forms::Fn(&Expression(
			r#"MethodName == "a" && MethodName == "b""#
		)))
		.is_empty()
	);
}

/// Asserts a prefix rejects `dispose`, is extractable and is not enumerable.
#[test]
fn a_prefix_rejects_a_name_it_does_not_cover() {
	// For `starts_with("register_")`, `dispose` is not a member and the set is
	// not finite - two different answers to two questions.
	let Form = Forms::Fn(&Expression(r#"MethodName.starts_with("register_")"#));

	assert_eq!(Evaluate::Fn(&Form, "dispose"), Evaluation::Enum::False);

	assert!(Extraction::Fn(&Form));

	assert!(!Enumeration::Fn(&Form));
}

/// Asserts `LanguageFeatures` lists 37 operations and no unclaimed handler.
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
	assert_eq!(LanguageFeatures.Operation.len(), 37);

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
		Declining,

		Enumeration:true,

		Extraction:true,

		Name:Name.to_string(),

		Operation:vec![Operation.to_string()],

		Order,

		Predicate:Predicate::Enum::Exact(Claim.to_string()),

		Unclaimed:Vec::new(),

		Unimplemented:Vec::new(),
	}
}

/// Asserts an earlier non-declining claim marks a later operation `Shadowed`
/// by that domain.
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

/// Asserts a declining earlier domain leaves reachability empty.
#[test]
fn a_declining_domain_never_shadows() {
	assert!(
		crate::Track::Reachability::Fn(&vec![
			Fixture("First", 0, true, "shared", "shared"),
			Fixture("Second", 1, false, "other", "shared"),
		])
		.is_empty()
	);
}

/// Asserts an unreadable earlier claim yields `Unresolved`.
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

/// Asserts the real dispatch chain reports no `Shadowed` or `Unresolved`
/// finding.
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

/// Asserts the observation JSON schema, input digests, domain and binding
/// counts, demand count and IStat fields.
#[test]
fn publishes_the_observation() {
	let Model = Model();

	let Text = crate::Track::Observation::Fn(&Root(), &Model, None)
		.expect("the observation must serialise");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	assert_eq!(Value["Schema"], "TrackObservation/v1");

	assert_eq!(Value["Input"].as_array().unwrap().len(), Model.Input.len());

	assert_eq!(Value["Domain"].as_array().unwrap().len(), 29);

	assert_eq!(Value["Binding"].as_array().unwrap().len(), 37 + 4);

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

/// Asserts capability lookup resolves the 37 wires against the pinned Editor,
/// or skips when absent.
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

	assert_eq!(Rows.len(), 37);

	let Find = |Kind:&str| {
		Rows.iter()
			.find(|Each| Each.Kind == Kind)
			.unwrap_or_else(|| panic!("{Kind} must be a registration"))
	};

	// The method is read from the source, not assembled from the kind.
	assert_eq!(Find("Hover").API.as_deref(), Some("registerHoverProvider"));

	assert_eq!(
		Find("Completion").API.as_deref(),
		Some("registerCompletionItemProvider")
	);

	assert!(
		Find("Hover")
			.Evidence
			.as_deref()
			.unwrap()
			.contains("extHost.api.impl.ts")
	);

	let Resolved = Rows.iter().filter(|Each| Each.API.is_some()).count();

	assert!(
		Resolved >= 30,
		"only {Resolved} of 37 resolved to an upstream API"
	);
}

/// Asserts the observation carries semantic identity, evidence, a lookup miss
/// and a capability demand without the upstream.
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

	// Without the upstream the export records a `Protocol.Capability` demand
	// rather than leaving the absence implicit.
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

/// Asserts the codec keys, the hover binding codec and handler source, and
/// process lifetime.
#[test]
fn states_the_codec_a_registration_accepts() {
	let Keys = M!(Take_Ok(
		crate::Protocol::Codec::Fn(&Root()),
		Each,
		Each,
		panic!("the codec must be readable:\n{}", Each.join("\n"))
	));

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

/// Asserts the declared channel count and that both dispatch differences are
/// non-empty.
#[test]
fn reconciles_the_channel_table_with_the_dispatch() {
	let (Declared, Dispatched, Undispatched) =
		M!(Take_Ok(crate::Protocol::Channel::Missing(&Root()), Each, Each, {
			panic!("the channel sets must be readable:\n{}", Each.join("\n"))
		}));

	println!(
		"declared={Declared} dispatch-only={} undispatched={}",
		Dispatched.len(),
		Undispatched.len()
	);

	// `Missing` compares Common's declared channels with the literal and
	// `Store::Vocabulary::IPC` constant arms of the largest dispatch table.
	// The declared count is pinned; the two differences are only checked
	// non-empty.
	assert_eq!(Declared, 568);

	assert!(Dispatched.len() > 0);

	assert!(Undispatched.len() > 0);
}

/// Asserts the four file-type values, or skips when the pinned Editor is
/// absent.
#[test]
fn derives_the_file_type_contract() {
	let Editor = Root().join("../../../Dependency/Microsoft/Dependency/Editor");

	if !Editor.join(crate::Protocol::FileType::SOURCE).exists() {
		return;
	}

	let Rows =
		M!(Take_Ok(crate::Protocol::FileType::Fn(&Editor), Each, Each, {
			panic!("the declaration must be readable:\n{}", Each.join("\n"))
		}));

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

/// Asserts the literal inventory finds 37 registration wires and every row has
/// an owner and line.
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

	assert_eq!(
		Rows.iter()
			.filter(|Each| {
				Each.Value.starts_with("register_")
					&& Each.Value.ends_with("_provider")
			})
			.count(),
		37
	);

	assert!(
		Rows.iter().any(|Each| Each.Kind == "Str" && Each.Value == "options")
	);

	assert!(Rows.iter().all(|Each| !Each.Owner.is_empty() && Each.Line > 0));
}

/// Asserts the wire-set difference equals the caller comparison, or skips when
/// the caller contract is absent.
#[test]
fn compares_the_wire_set_with_the_caller() {
	if !Root().join(crate::Protocol::Contract::SOURCE).exists() {
		return;
	}

	let (MountainOnly, CallerOnly) = M!(Take_Ok(
		crate::Protocol::Contract::Fn(&Root(), &Model().Provider),
		Each,
		Each,
		{ panic!("the contract must be readable:\n{}", Each.join("\n")) }
	));

	// The two tables are compared as sets, so a name either side declares and
	// the other does not is reported rather than assumed away.
	assert_eq!(MountainOnly.len() + CallerOnly.len(), {
		let Declared = crate::Protocol::Contract::Declared(&Root())
			.expect("the caller must declare wires");

		let Ours:bbtree::unsync::BBTreeSet<String> =
			Model().Provider.iter().map(|Each| Each.Wire.clone()).collect();

		Ours.symmetric_difference(&Declared).count()
	});
}

/// Asserts the structural dispatch read finds literal and vocabulary-constant
/// main-table channels.
#[test]
fn reads_the_dispatch_arms_instead_of_scanning_text() {
	let Arms =
		M!(Take_Ok(crate::Protocol::Dispatch::Fn(&Root()), Each, Each, {
			panic!("the dispatch must be readable:\n{}", Each.join("\n"))
		}));

	let Lexical =
		crate::Protocol::Channel::Scanned(&Root()).expect("the scan must run");

	println!("arms={} lexical={}", Arms.len(), Lexical.len());

	assert!(Arms.contains("cocoon:notify"));

	assert!(
		Arms.contains("logger:log"),
		"the Store::Vocabulary::IPC constant arm resolves through Vocabulary.rs"
	);

	// The structural read resolves vocabulary constant arms to wires the
	// lexical scan of quoted strings cannot see; the scan remains the
	// candidate set of quoted strings.
	assert!(
		Arms.len() >= 100,
		"the structural read resolves the dispatch table's literal and \
		 vocabulary-constant arms (got {} vs {} scanned)",
		Arms.len(),
		Lexical.len()
	);
}

/// Asserts every feature the source tests is declared, while a fixture with an
/// undeclared feature is still reported.
#[test]
fn reports_no_undeclared_feature_in_the_tree() {
	let Undeclared = M!(Take_Ok(
		crate::Protocol::Feature::Undeclared(&Root()),
		Each,
		Each,
		{ panic!("the feature sets must be readable:\n{}", Each.join("\n")) }
	));

	println!("undeclared={Undeclared:?}");

	// Every feature the source tests is declared in Mountain's manifest.
	assert!(Undeclared.is_empty(), "{Undeclared:?}");

	// The detector still reports one: a fixture manifest without `Missing`
	// must yield that undeclared name.
	let Fixture = Scratch("feature-undeclared");

	Write(&Fixture.join("Cargo.toml"), "[features]\nTest = []\n");

	Write(
		&Fixture.join("Configuration/Source/Probe.rs"),
		"#[cfg(feature = \"Missing\")]\nfn Probe() {}\n",
	);

	let Found = M!(Take_Ok(
		crate::Protocol::Feature::Undeclared(&Fixture),
		Each,
		Each,
		{
			panic!(
				"the fixture feature sets must be readable:\n{}",
				Each.join("\n")
			)
		}
	));

	assert_eq!(Found, vec!["Missing".to_string()]);
}

/// Asserts no undeclared feature occurs in this tree, while a fixture
/// occurrence is located with its source and a positive line.
#[test]
fn locates_every_undeclared_feature() {
	let Rows = M!(Take_Ok(
		crate::Protocol::Feature::UndeclaredAt(&Root()),
		Each,
		Each,
		{ panic!("the feature sites must be readable:\n{}", Each.join("\n")) }
	));

	// A name without a location is a rumour; the audit asks for the occurrence.
	assert!(Rows.is_empty(), "{Rows:?}");

	// The detector still locates one: a fixture source file naming an
	// undeclared feature yields one row with its source and line.
	let Fixture = Scratch("feature-located");

	Write(&Fixture.join("Cargo.toml"), "[features]\nTest = []\n");

	Write(
		&Fixture.join("Configuration/Source/Probe.rs"),
		"#[cfg(feature = \"Missing\")]\nfn Probe() {}\n",
	);

	let Found = M!(Take_Ok(
		crate::Protocol::Feature::UndeclaredAt(&Fixture),
		Each,
		Each,
		{
			panic!(
				"the fixture feature sites must be readable:\n{}",
				Each.join("\n")
			)
		}
	));

	assert_eq!(Found.len(), 1);

	assert_eq!(Found[0].Name, "Missing");

	assert!(
		Found[0].Source.ends_with("Configuration/Source/Probe.rs"),
		"{}",
		Found[0].Source
	);

	assert!(Found[0].Line > 0);
}

/// Asserts policy values are found with non-empty owners and positive lines.
#[test]
fn inventories_the_runtime_policy_values() {
	let Rows = M!(Take_Ok(crate::Protocol::Policy::Fn(&Root()), Each, Each, {
		panic!("the policy values must be readable:\n{}", Each.join("\n"))
	}));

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

/// Asserts emitted events reconcile with the declared registry.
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

	assert_eq!(
		(Emitted.len() - Undeclared.len()) + Unemitted.len(),
		Declared.len()
	);
}

/// Asserts 12 lanes: 8 High, 4 Low, and no Normal row.
#[test]
fn reads_the_scheduler_lanes_from_their_table() {
	let Rows =
		M!(Take_Ok(crate::Protocol::Priority::Fn(&Root()), Each, Each, {
			panic!("the lane table must be readable:\n{}", Each.join("\n"))
		}));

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
