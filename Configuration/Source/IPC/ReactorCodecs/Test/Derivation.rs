//! # LibraryMountain::IPC::ReactorCodecs::Test::Derivation: codecs derived from schema signatures
//!
//! ## Contract
//!
//! - `Codecs::From_Schema` derives one codec per descriptor with a signature,
//!   sorted by id, and skips descriptors without one.
//! - Parameter names, optional/rest flags, shapes, return shapes and return
//!   kinds come from the `Signature`; no validator is hand-authored.
//! - `Validate_Args`, `Validate_Named_Args` and `Validate_Result` enforce the
//!   derived shapes with structured errors.
//! - `Codecs::Build`/`Current` return an empty collection without the
//!   `ReactorSchema` feature and the canonical schema's codecs with it.
//!
//! ## Limits
//!
//! - Synthetic descriptors only; canonical descriptors are covered under the
//!   `ReactorSchema` feature by the sibling suite.

/// Build one synthetic descriptor.
fn Descriptor(ID: &str, Signature_Text: Option<&str>) -> Descriptor {
	Descriptor {
		id: ID.to_string(),

		plane: Plane::RendererExtHost,

		mechanism: Mechanism::VSCodeAPI,

		namespace: "test".to_string(),

		name: ID.rsplit('.').next().unwrap_or(ID).to_string(),

		signature: Signature_Text.map(Signature::Parse),

		contract: Contract::Request(),

		capability: None,

		fallback: None,

		provider: "test".to_string(),

		source: "test".to_string(),
	}
}

/// A schema with typed, optional, rest, object, thenable and empty signatures.
fn Sample_Schema() -> Schema {
	Schema::new(vec![
		Descriptor(
			"test.echo",
			Some("echo(text: string, times?: number): boolean"),
		),
		Descriptor(
			"test.list",
			Some("list(prefix?: string, ...tags: string[]): string[]"),
		),
		Descriptor(
			"test.object",
			Some(
				"configure(options: { name: string; retries?: number; nested: { enabled: boolean } }): Thenable<{ ok: boolean }>",
			),
		),
		Descriptor(
			"test.read",
			Some("read(): { ok: boolean; count?: number }"),
		),
		Descriptor("test.empty", Some("bare()")),
		Descriptor("test.unsigned", None),
	])
}

#[test]
fn From_Schema_Derives_Methods_From_Signatures() {
	let Schema = Sample_Schema();

	let Codecs = Codecs::From_Schema(&Schema);

	assert_eq!(Codecs.len(), 5);

	assert!(!Codecs.is_empty());

	assert_eq!(Codecs.iter().count(), 5);

	assert_eq!(Codecs.methods().len(), 5);

	assert_eq!(
		Codecs.iter().map(|Method| Method.id.as_str()).collect::<Vec<_>>(),
		vec![
			"test.echo",
			"test.empty",
			"test.list",
			"test.object",
			"test.read",
		]
	);

	assert!(Codecs.find("test.unsigned").is_none());

	assert!(Codecs.find("test.missing").is_none());

	assert!(Codecs.find("").is_none());

	// Derivation is deterministic.
	assert_eq!(Codecs, Codecs::From_Schema(&Sample_Schema()));

	// echo(text: string, times?: number): boolean
	let Echo = Codecs.find("test.echo").expect("echo codec");

	assert_eq!(Echo.params.len(), 2);

	assert_eq!(Echo.params[0].name, "text");

	assert_eq!(Echo.params[0].shape, Reactor::Codec::Shape::Shape::String);

	assert!(!Echo.params[0].optional);

	assert!(!Echo.params[0].rest);

	assert_eq!(Echo.params[1].name, "times");

	assert_eq!(Echo.params[1].shape, Reactor::Codec::Shape::Shape::Number);

	assert!(Echo.params[1].optional);

	assert!(!Echo.params[1].rest);

	assert_eq!(Echo.returns, Reactor::Codec::Shape::Shape::Boolean);

	assert_eq!(Echo.return_kind, ReturnKind::Value);

	assert_eq!(Echo.Min_Args(), 1);

	assert_eq!(Echo.Max_Args(), Some(2));

	assert!(Echo.Validate_Args(&[json!("hi")]).is_ok());

	assert!(Echo.Validate_Args(&[json!("hi"), json!(3)]).is_ok());

	let Error = Echo.Validate_Args(&[json!(1)]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Error.expected, "string");

	let Error = Echo.Validate_Args(&[json!("hi"), json!("three")]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string(), "[1]".to_string()]);

	assert_eq!(Error.expected, "number");

	let Error = Echo.Validate_Args(&[]).unwrap_err();

	assert_eq!(Error.expected, "at least 1 argument");

	assert!(Error.message.contains("text"));

	let Error =
		Echo.Validate_Args(&[json!("hi"), json!(1), json!(2)]).unwrap_err();

	assert_eq!(Error.expected, "at most 2 arguments");

	assert_eq!(Error.actual, "3 arguments");

	assert!(Echo.Validate_Result(&json!(true)).is_ok());

	let Error = Echo.Validate_Result(&json!("yes")).unwrap_err();

	assert_eq!(Error.path, Vec::<String>::new());

	assert_eq!(Error.expected, "boolean");

	assert_eq!(Error.actual, "\"yes\"");

	assert!(
		Echo.Validate_Named_Args(&Support::Named_Args(&[(
			"text",
			json!("hi")
		)]))
		.is_ok()
	);

	assert!(
		Echo.Validate_Named_Args(&Support::Named_Args(&[
			("text", json!("hi")),
			("times", json!(2))
		]))
		.is_ok()
	);

	let Error =
		Echo.Validate_Named_Args(&Support::Named_Args(&[])).unwrap_err();

	assert_eq!(Error.path, vec!["text".to_string()]);

	assert_eq!(Error.actual, "missing");

	assert_eq!(Error.message, "missing required argument \"text\"");

	let Error = Echo
		.Validate_Named_Args(&Support::Named_Args(&[
			("text", json!("hi")),
			("times", json!("two")),
		]))
		.unwrap_err();

	assert_eq!(Error.path, vec!["times".to_string()]);

	assert_eq!(Error.expected, "number");

	// list(prefix?: string, ...tags: string[]): string[]
	let List = Codecs.find("test.list").expect("list codec");

	assert_eq!(List.params.len(), 2);

	assert_eq!(List.params[0].name, "prefix");

	assert!(List.params[0].optional);

	assert_eq!(List.params[0].shape, Reactor::Codec::Shape::Shape::String);

	assert_eq!(List.params[1].name, "tags");

	assert!(List.params[1].rest);

	assert_eq!(
		List.params[1].shape,
		Reactor::Codec::Shape::Shape::Array(Box::new(Reactor::Codec::Shape::Shape::String))
	);

	assert_eq!(List.Min_Args(), 0);

	assert_eq!(List.Max_Args(), None);

	assert!(List.Validate_Args(&[]).is_ok());

	assert!(List.Validate_Args(&[json!("p")]).is_ok());

	assert!(List.Validate_Args(&[json!("p"), json!("a"), json!("b")]).is_ok());

	let Error =
		List.Validate_Args(&[json!("p"), json!("a"), json!(1)]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string(), "[2]".to_string()]);

	assert_eq!(Error.expected, "string");

	let Error = List.Validate_Args(&[json!(1)]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Error.expected, "string");

	// configure(options: { name: string; retries?: number; nested: { enabled:
	// boolean } }): Thenable<{ ok: boolean }>
	let Configure = Codecs.find("test.object").expect("configure codec");

	assert_eq!(Configure.params.len(), 1);

	assert_eq!(Configure.params[0].name, "options");

	assert_eq!(
		Configure.params[0].shape,
		Reactor::Codec::Shape::Shape::Object(vec![
			("name".to_string(), Reactor::Codec::Shape::Shape::String, false),
			("retries".to_string(), Reactor::Codec::Shape::Shape::Number, true),
			(
				"nested".to_string(),
				Reactor::Codec::Shape::Shape::Object(vec![(
					"enabled".to_string(),
					Reactor::Codec::Shape::Shape::Boolean,
					false,
				)]),
				false,
			),
		])
	);

	assert_eq!(
		Configure.returns,
		Reactor::Codec::Shape::Shape::Thenable(Box::new(
			Reactor::Codec::Shape::Shape::Object(vec![(
				"ok".to_string(),
				Reactor::Codec::Shape::Shape::Boolean,
				false,
			)])
		))
	);

	assert_eq!(Configure.return_kind, ReturnKind::Thenable);

	assert!(
		Configure
			.Validate_Args(&[json!({"name": "x", "nested": {"enabled": true}})])
			.is_ok()
	);

	// Extra object fields are allowed by the underlying shape.
	assert!(
		Configure
			.Validate_Args(&[
				json!({"name": "x", "nested": {"enabled": true}, "extra": 1})
			])
			.is_ok()
	);

	assert!(
		Configure
			.Validate_Args(&[
				json!({"name": "x", "retries": 2, "nested": {"enabled": false}})
			])
			.is_ok()
	);

	let Error = Configure.Validate_Args(&[json!({"name": "x"})]).unwrap_err();

	assert_eq!(
		Error.path,
		vec!["args".to_string(), "[0]".to_string(), "nested".to_string(),]
	);

	assert_eq!(Error.expected, "{ enabled: boolean }");

	assert_eq!(Error.actual, "missing");

	assert!(Error.message.contains("nested"));

	let Error = Configure
		.Validate_Args(&[json!({"name": "x", "nested": {"enabled": "yes"}})])
		.unwrap_err();

	assert_eq!(
		Error.path,
		vec![
			"args".to_string(),
			"[0]".to_string(),
			"nested".to_string(),
			"enabled".to_string(),
		]
	);

	assert_eq!(Error.expected, "boolean");

	let Error = Configure
		.Validate_Args(&[
			json!({"name": "x", "nested": {"enabled": true}, "retries": "two"}),
		])
		.unwrap_err();

	assert_eq!(
		Error.path,
		vec!["args".to_string(), "[0]".to_string(), "retries".to_string()]
	);

	assert_eq!(Error.expected, "number");

	assert!(Configure.Validate_Args(&[json!("not an object")]).is_err());

	// Thenable results are metadata-only and accept any value.
	assert!(Configure.Validate_Result(&json!({"ok": true})).is_ok());

	assert!(Configure.Validate_Result(&json!("anything")).is_ok());

	assert!(Configure.Validate_Result(&json!(null)).is_ok());

	// read(): { ok: boolean; count?: number }
	let Read = Codecs.find("test.read").expect("read codec");

	assert!(Read.params.is_empty());

	assert_eq!(Read.Min_Args(), 0);

	assert_eq!(Read.Max_Args(), Some(0));

	assert!(Read.Validate_Args(&[]).is_ok());

	assert!(Read.Validate_Args(&[json!(1)]).is_err());

	assert!(Read.Validate_Result(&json!({"ok": true})).is_ok());

	assert!(Read.Validate_Result(&json!({"ok": true, "count": 2})).is_ok());

	let Error = Read.Validate_Result(&json!({"ok": "yes"})).unwrap_err();

	assert_eq!(Error.path, vec!["ok".to_string()]);

	assert_eq!(Error.expected, "boolean");

	let Error = Read.Validate_Result(&json!({})).unwrap_err();

	assert_eq!(Error.path, vec!["ok".to_string()]);

	assert_eq!(Error.actual, "missing");

	let Error =
		Read.Validate_Result(&json!({"count": "2", "ok": true})).unwrap_err();

	assert_eq!(Error.path, vec!["count".to_string()]);

	assert_eq!(Error.expected, "number");

	// bare(): no parameters and no return annotation -> Unknown return.
	let Empty = Codecs.find("test.empty").expect("empty codec");

	assert!(Empty.params.is_empty());

	assert_eq!(Empty.returns, Reactor::Codec::Shape::Shape::Unknown);

	assert_eq!(Empty.return_kind, ReturnKind::Unknown);

	assert!(Empty.Validate_Args(&[]).is_ok());

	assert!(Empty.Validate_Args(&[json!(1)]).is_err());

	assert!(Empty.Validate_Result(&json!({"any": [1, 2]})).is_ok());

	// An empty schema yields no codecs.
	let Empty_Codecs = Codecs::From_Schema(&Schema::new(Vec::new()));

	assert_eq!(Empty_Codecs.len(), 0);

	assert!(Empty_Codecs.is_empty());

	assert_eq!(Empty_Codecs.iter().count(), 0);

	assert!(Empty_Codecs.find("test.echo").is_none());

	let Summary = Empty_Codecs.summary();

	assert_eq!(Summary.codecs, 0);

	assert_eq!(Summary.params, 0);

	assert_eq!(Summary.returns, 0);

	assert_eq!(Summary.unknown_shapes, 0);

	assert_eq!(Summary.named_refs, 0);
}

#[test]
fn Summary_Counts_Derived_Codecs() {
	let Codecs = Codecs::From_Schema(&Sample_Schema());

	let Summary = Codecs.summary();

	assert_eq!(Summary.codecs, 5);

	// echo 2 + list 2 + configure 1 = 5 parameters.
	assert_eq!(Summary.params, 5);

	assert_eq!(Summary.returns, 5);

	// Only `test.empty` has an `Unknown` return shape.
	assert_eq!(Summary.unknown_shapes, 1);

	assert_eq!(Summary.named_refs, 0);

	assert_eq!(
		Summary.descriptor_codecs,
		super::super::DescriptorCodec::All().len()
	);

	assert_eq!(Summary, Codecs.summary());

	assert_eq!(Summary, Codecs::From_Schema(&Sample_Schema()).summary());

	let Lines = Summary.lines();

	assert_eq!(
		Lines,
		vec![
			"codecs=5".to_string(),
			format!(
				"descriptor_codecs={}",
				super::super::DescriptorCodec::All().len()
			),
			"named_refs=0".to_string(),
			"params=5".to_string(),
			"returns=5".to_string(),
			"unknown_shapes=1".to_string(),
		]
	);

	let mut Sorted = Lines.clone();

	Sorted.sort();

	assert_eq!(Lines, Sorted);
}

#[test]
fn Build_And_Current_Adapt_To_Features() {
	// `Current` is always one shared lazy instance.
	assert!(std::ptr::eq(Codecs::Current(), Codecs::Current()));

	#[cfg(feature = "ReactorSchema")]
	{
		let Built = Codecs::Build();

		assert_eq!(
			Built,
			Codecs::From_Schema(
				crate::IPC::ReactorSchema::Canonical::Canonical::Current()
			)
		);

		assert_eq!(Codecs::Current(), &Built);

		assert_eq!(
			Built.len(),
			crate::IPC::ReactorSchema::Canonical::Canonical::Current()
				.summary()
				.with_signature
		);

		assert!(!Built.is_empty());
	}

	#[cfg(not(feature = "ReactorSchema"))]
	{
		let Built = Codecs::Build();

		assert!(Built.is_empty());

		assert_eq!(Built.len(), 0);

		assert_eq!(Codecs::Current(), &Built);

		assert!(Codecs::Current().find("authentication.getAccounts").is_none());
	}
}

use Reactor::Routing::Contract::Contract;
use Reactor::Schema::Descriptor::Descriptor;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Plane::Plane;
use Reactor::Schema::ReturnKind::ReturnKind;
use Reactor::Schema::Schema::Schema;
use Reactor::Schema::Signature::Signature;
use serde_json::json;

use super::{super::Codecs, Support};
