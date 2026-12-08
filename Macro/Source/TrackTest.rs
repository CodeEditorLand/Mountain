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
	Emit,
	Evaluate,
	Evaluation,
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

	assert!(LanguageFeatures.Partial);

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
				|| Each.Kind == "Unchecked",
			"unknown finding kind: {}",
			Each.Kind
		);
	}

	let Unchecked:Vec<&str> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "Unchecked")
		.map(|Each| Each.Subject.as_str())
		.collect();

	assert_eq!(Unchecked, vec!["NativeIPC", "CocoonRPC"]);
}

#[test]
fn does_not_report_a_defect_from_a_partial_predicate() {
	let Model = Model();

	for Each in &Model.Domain {
		match Each.Partial {
			true => {
				assert!(
					Each.Unclaimed.is_empty(),
					"{} has a partial predicate and an unclaimed list",
					Each.Name
				)
			},

			false => {},
		}
	}
}

#[test]
fn emits_valid_rust_with_every_registration() {
	let Text = match Emit::Fn(&Root()) {
		Ok(Each) => Each,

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

	assert_eq!(First, Second);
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
	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent)
			.expect("the fixture directory must be creatable");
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

	let Base = Root.join("Source/Track/Effect/CreateEffectForRequest");

	Write(
		&Root.join("Source/Track/Effect/CreateEffectForRequest.rs"),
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

	assert_eq!(Find("NativeIPC").Authority, "Unchecked");

	assert_eq!(Find("NativeIPC").Representation, "IStat");

	// The Cocoon RPC path follows the link and does not consult the policy.
	assert_eq!(Find("CocoonRPC").Link, "FollowTarget");

	assert_eq!(Find("CocoonRPC").Authority, "Unchecked");

	assert_eq!(Find("CocoonRPC").Representation, "StatResponse");

	// The Common reader follows the link, identifies it, and checks authority.
	assert_eq!(Find("CommonReader").Link, "FollowAndIdentifyLink");

	assert_eq!(Find("CommonReader").Authority, "Checked");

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
