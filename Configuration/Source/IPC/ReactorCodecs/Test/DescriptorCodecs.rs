//! # LibraryMountain::IPC::ReactorCodecs::Test::DescriptorCodecs: the twelve file command wires
//!
//! ## Contract
//!
//! - `DescriptorCodec::All()` includes one codec per row of
//!   `CommandDescriptor::All::File::Fn()` in ascending wire order, merged
//!   with the `ReactorDomainCommands` rows when that feature is also enabled;
//!   `For(wire)` returns the same codec for every file wire and `None` for
//!   unknown wires. The domain rows and the merged table are covered by
//!   `DomainDescriptorCodecs`.
//! - Argument names, required flags, sources and shapes match the declared
//!   `ArgSpec` rows: `path` -> string or URI-like object union, `string` ->
//!   `String`, `json` -> `Any`, `bool` -> `Boolean`, `number` -> `Number`,
//!   `content` -> the `BufferBytes` union.
//! - For every wire, generated valid arguments validate; a wrong type at any
//!   declared source fails with the structured source path; missing required
//!   arguments fail with `actual = "missing"`; extra positional arguments are
//!   ignored.
//! - `Validation::Decode` / `Validate_Args_For_Decode` accept every value for
//!   an optional boolean field (runtime coercion to `false`) while strict
//!   `Validate_Args` still rejects non-booleans there.
//! - Results are `Any` and accept every JSON value.
//! - Under `ReactorSchema`, synthesized canonical command methods carry the
//!   same parameter shapes as the descriptor codecs.
//!
//! ## Limits
//!
//! - No handler is executed and no production decoder is invoked.


use Reactor::Codec::Shape;

use serde_json::{Map, Value, json};

use crate::IPC::CommandDescriptor::{
	All::File as All,
	ArgKind,
	ArgSource,
	CommandDescriptor,
};

use super::super::{
	DescriptorArgumentSource,
	DescriptorCodec,
	Shape_For_ArgKind,
	Validation,
};

/// A valid JSON value for one declared argument kind.
fn Valid_Value(Kind:ArgKind::ArgumentKind) -> Value {

	match Kind {
		ArgKind::ArgumentKind::Path | ArgKind::ArgumentKind::String => json!("/tmp/example"),

		ArgKind::ArgumentKind::JSON => json!({"any": [1, "two", null]}),

		ArgKind::ArgumentKind::Bool => json!(true),

		ArgKind::ArgumentKind::Number => json!(1),

		ArgKind::ArgumentKind::Content => json!("content"),
	}
}

/// A wrong-typed JSON value for one declared argument kind, when one exists.
fn Invalid_Value(Kind:ArgKind::ArgumentKind) -> Option<Value> {

	match Kind {
		ArgKind::ArgumentKind::Path | ArgKind::ArgumentKind::String => Some(json!(42)),

		ArgKind::ArgumentKind::JSON => None,

		ArgKind::ArgumentKind::Bool => Some(json!("yes")),

		ArgKind::ArgumentKind::Number => Some(json!("1")),

		ArgKind::ArgumentKind::Content => Some(json!(true)),
	}
}

/// The error path expected for a value read from `Source`.
fn Expected_Path(Source:ArgSource::ArgumentSource) -> Vec<String> {

	match Source {
		ArgSource::ArgumentSource::Positional(Index) => {
			vec!["args".to_string(), format!("[{Index}]")]
		},

		ArgSource::ArgumentSource::Named(Key) => {
			vec!["args".to_string(), "[0]".to_string(), Key.to_string()]
		},

		ArgSource::ArgumentSource::Field { index, key } => {
			vec!["args".to_string(), format!("[{index}]"), key.to_string()]
		},
	}
}

/// Ensure a JSON value is an object and return it mutably.
fn Ensure_Object(Value:&mut Value) -> &mut Map<String, Value> {

	if !Value.is_object() {
		*Value = json!({});
	}

	Value.as_object_mut().expect("object")
}

/// Place one argument value at the position named by `Source`.
fn Place(Args:&mut Vec<Value>, Source:ArgSource::ArgumentSource, Value:Value) {

	match Source {
		ArgSource::ArgumentSource::Positional(Index) => {
			while Args.len() <= Index {
				Args.push(json!(null));
			}

			Args[Index] = Value;
		},

		ArgSource::ArgumentSource::Named(Key) => {
			if Args.is_empty() {
				Args.push(json!({}));
			}

			Ensure_Object(&mut Args[0]).insert(Key.to_string(), Value);
		},

		ArgSource::ArgumentSource::Field { index, key } => {
			while Args.len() <= index {
				Args.push(json!(null));
			}

			Ensure_Object(&mut Args[index]).insert(key.to_string(), Value);
		},
	}
}

/// Build valid arguments for every declared argument of `Command`.
fn Args_For(Command:&'static CommandDescriptor::CommandDescriptor) -> Vec<Value> {

	let mut Args:Vec<Value> = Vec::new();

	for Spec in Command.args {
		Place(&mut Args, Spec.source, Valid_Value(Spec.kind));
	}

	Args
}

#[test]
fn Every_File_Wire_Has_A_Descriptor_Codec() {

	let Commands = All::Fn();

	assert!(!Commands.is_empty());

	let Codecs = DescriptorCodec::All();

	let Wires:Vec<&str> =
		Codecs.iter().map(|Codec| Codec.wire.as_str()).collect();

	let mut Expected:Vec<&str> =
		Commands.iter().map(|Command| Command.wire).collect();

	#[cfg(feature = "ReactorDomainCommands")]
	Expected.extend(
		crate::IPC::CommandDescriptor::All::Domain::Fn()
			.iter()
			.map(|Command| Command.wire),
	);

	Expected.sort_unstable();

	assert_eq!(Codecs.len(), Expected.len());

	assert_eq!(Wires, Expected);

	let Unique:BBTreeSet<&str> = Wires.iter().copied().collect();

	assert_eq!(Unique.len(), Wires.len());

	for Command in Commands {
		let Codec = Codecs
			.iter()
			.find(|Codec| Codec.wire == Command.wire)
			.expect("file codec in the central table");

		assert_eq!(
			&DescriptorCodec::For(Command.wire).expect("codec for wire"),

			Codec
		);

		assert_eq!(Codec.args.len(), Command.args.len());

		assert_eq!(Codec.result, Shape::Any);

		assert_eq!(Codec.result_layout, Command.result_layout);

		// Results are `Any`: every JSON value validates.
		for Value in [
			json!(null),

			json!(true),

			json!(1),

			json!("x"),

			json!([]),

			json!({"any": [1]}),
		] {
			assert!(
				Codec.Validate_Result(&Value).is_ok(),

				"wire {}",

				Command.wire
			);
		}

		for (Arg, Spec) in Codec.args.iter().zip(Command.args.iter()) {
			assert_eq!(Arg.name, Spec.name, "wire {}", Command.wire);

			assert_eq!(Arg.required, Spec.required, "wire {}", Command.wire);

			assert_eq!(
				Arg.source,

				DescriptorArgumentSource::From_ArgSource(Spec.source),

				"wire {}",

				Command.wire
			);

			match Spec.kind {
				ArgKind::ArgumentKind::Path => {
					assert_eq!(
						Arg.shape,

						Shape_For_ArgKind(ArgKind::ArgumentKind::Path),

						"wire {}",

						Command.wire
					);

					// Path strings and every URI-like object shape
					// `PathExtraction` reads validate structurally.
					for Good in [
						json!("/tmp/example"),

						json!({"fsPath":"C:\\example"}),

						json!({"path":"/tmp/example","scheme":"file"}),

						json!({"external":"file:///tmp/example"}),

						json!({"fsPath":"/tmp/a","path":"/tmp/a","scheme":"file"}),
					] {
						assert!(
							Arg.shape.Validate(&Good).is_ok(),

							"path {Good} rejected for {}",

							Command.wire
						);
					}

					for Bad in [
						json!(42),

						json!({}),

						json!({"path":42}),

						json!({"fsPath":true}),

						json!({"external":[]}),
					] {
						assert!(
							Arg.shape.Validate(&Bad).is_err(),

							"path {Bad} accepted for {}",

							Command.wire
						);
					}
				},

				ArgKind::ArgumentKind::String => {
					assert_eq!(
						Arg.shape,

						Shape::String,

						"wire {}",

						Command.wire
					);
				},

				ArgKind::ArgumentKind::JSON => {
					assert_eq!(Arg.shape, Shape::Any, "wire {}", Command.wire);
				},

				ArgKind::ArgumentKind::Bool => {
					assert_eq!(
						Arg.shape,

						Shape::Boolean,

						"wire {}",

						Command.wire
					);
				},

				ArgKind::ArgumentKind::Number => {
					assert_eq!(
						Arg.shape,

						Shape::Number,

						"wire {}",

						Command.wire
					);
				},

				ArgKind::ArgumentKind::Content => {
					assert_eq!(
						Arg.shape,

						Shape_For_ArgKind(ArgKind::ArgumentKind::Content),

						"wire {}",

						Command.wire
					);

					// The content union mirrors `BufferBytes`: string, any
					// array, `{ buffer: string | any[] }` or an object
					// without `buffer`.
					for Good in [
						json!("hello"),

						json!([104, 105]),

						json!([0, 1, 255, 256, -1, "dropped"]),

						json!({"buffer": "aGk="}),

						json!({"buffer": "%%% not base64 %%%"}),

						json!({"buffer": [104, 105]}),

						json!({"buffer": [true, "dropped", 256]}),

						json!({"key": "value"}),

						json!(""),
					] {
						assert!(
							Arg.shape.Validate(&Good).is_ok(),

							"content {Good} rejected"
						);
					}

					for Bad in [
						json!(true),

						json!(42),

						json!({"buffer": true}),

						json!({"buffer": 42}),

						json!({"buffer": null}),

						json!(null),
					] {
						assert!(
							Arg.shape.Validate(&Bad).is_err(),

							"content {Bad} accepted"
						);
					}
				},
			}
		}
	}

	assert_eq!(DescriptorCodec::For("no:such:wire"), None);

	assert_eq!(DescriptorCodec::For(""), None);

	assert_eq!(DescriptorCodec::For("file:notACommand"), None);
}

#[test]
fn Validate_Args_Accepts_Valid_And_Rejects_Invalid_For_Every_Wire() {

	for Command in All::Fn() {
		let Codec = DescriptorCodec::For(Command.wire).expect("codec for wire");

		let Args = Args_For(Command);

		if let Err(Error) = Codec.Validate_Args(&Args) {
			panic!(
				"valid args rejected for {}: {} (args: {:?})",

				Command.wire, Error, Args
			);
		}

		// Undeclared extra positional arguments are ignored.
		let mut Extra = Args.clone();

		Extra.push(json!("extra"));

		Extra.push(json!(99));

		assert!(
			Codec.Validate_Args(&Extra).is_ok(),

			"extra args rejected for {}",

			Command.wire
		);

		// Wrong type at every declared source fails at the source path.
		for (Index, Spec) in Command.args.iter().enumerate() {
			let Some(Bad) = Invalid_Value(Spec.kind) else {
				continue;
			};

			let mut Bad_Args = Args.clone();

			Place(&mut Bad_Args, Spec.source, Bad);

			let Error = match Codec.Validate_Args(&Bad_Args) {
				Ok(()) => {
					panic!(
						"invalid arg accepted for {} ({})",

						Command.wire, Spec.name
					)
				},

				Err(Error) => Error,
			};

			assert_eq!(
				Error.path,

				Expected_Path(Spec.source),

				"wire {} arg {}",

				Command.wire,

				Spec.name
			);

			assert_eq!(
				Error.expected,

				Codec.args[Index].shape.Describe(),

				"wire {} arg {}",

				Command.wire,

				Spec.name
			);

			assert!(!Error.actual.is_empty());

			assert_eq!(
				Error,

				Codec.Validate_Args(&Bad_Args).unwrap_err(),

				"non-deterministic error for {}",

				Command.wire
			);
		}

		// Missing first required argument fails at its source path.
		if let Some(Spec) = Command.args.iter().find(|Spec| Spec.required) {
			let mut Missing = Args.clone();

			match Spec.source {
				ArgSource::ArgumentSource::Positional(Position) => {
					// Truncate instead of removing: removing would shift later
					// arguments into `Position`, so the missing argument would
					// be a later one. Truncating makes `Position` itself absent
					// while every earlier argument stays valid.
					if Missing.len() > Position {
						Missing.truncate(Position);
					}
				},

				ArgSource::ArgumentSource::Field { index, key } => {
					if let Some(Object) =
						Missing.get_mut(index).and_then(Value::as_object_mut)

					{
						Object.remove(key);
					}
				},

				ArgSource::ArgumentSource::Named(Key) => {
					if let Some(Object) =
						Missing.first_mut().and_then(Value::as_object_mut)

					{
						Object.remove(Key);
					}
				},
			}

			let Error = match Codec.Validate_Args(&Missing) {
				Ok(()) => {
					panic!("missing required arg accepted for {}", Command.wire)
				},

				Err(Error) => Error,
			};

			assert_eq!(
				Error.path,

				Expected_Path(Spec.source),

				"wire {} missing {}",

				Command.wire,

				Spec.name
			);

			assert_eq!(Error.actual, "missing");

			assert!(
				Error.message.contains(&format!(
					"missing required argument \"{}\"",

					Spec.name
				)),

				"wire {}: {}",

				Command.wire,

				Error.message
			);
		}
	}
}

#[test]
fn Specific_Wire_Validation_Examples() {

	// file:readFile takes one required path (modeled as a string).
	let Read =
		DescriptorCodec::For("file:readFile").expect("file:readFile codec");

	assert_eq!(Read.args.len(), 1);

	assert!(Read.Validate_Args(&[json!("/tmp/a")]).is_ok());

	let Error = Read.Validate_Args(&[json!(42)]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Error.expected, Read.args[0].shape.Describe());

	assert_eq!(
		Error.expected,

		"string | { fsPath: string } | { path: string } | { external: string }"
	);

	// URI-like path objects accepted by `PathExtraction` pass validation.
	for Path_Object in [
		json!({"fsPath":"/tmp/a"}),

		json!({"path":"/tmp/a","scheme":"file"}),

		json!({"external":"file:///tmp/a"}),
	] {
		assert!(
			Read.Validate_Args(&[Path_Object.clone()]).is_ok(),

			"path object {Path_Object} rejected"
		);
	}

	for Not_A_Path in [
		json!({}),

		json!({"path":42}),

		json!({"scheme":"file"}),

		json!({"external":true}),
	] {
		assert!(
			Read.Validate_Args(&[Not_A_Path.clone()]).is_err(),

			"non-path object {Not_A_Path} accepted"
		);
	}

	let Error = Read.Validate_Args(&[]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Error.expected, Read.args[0].shape.Describe());

	assert_eq!(Error.actual, "missing");

	assert_eq!(Error.message, "missing required argument \"file path\"");

	// file:delete has a positional path and an optional `recursive` field read
	// from the second argument object.
	let Delete =
		DescriptorCodec::For("file:delete").expect("file:delete codec");

	assert_eq!(Delete.args.len(), 2);

	assert_eq!(Delete.args[1].name, "recursive");

	assert!(!Delete.args[1].required);

	assert_eq!(
		Delete.args[1].source,

		DescriptorArgumentSource::Field { index:1, key:"recursive" }
	);

	assert!(Delete.Validate_Args(&[json!("/tmp/a")]).is_ok());

	assert!(Delete.Validate_Args(&[json!("/tmp/a"), json!({})]).is_ok());

	assert!(
		Delete
			.Validate_Args(&[json!("/tmp/a"), json!({"recursive": true})])
			.is_ok()
	);

	assert!(
		Delete
			.Validate_Args(&[
				json!("/tmp/a"),

				json!({"recursive": false, "extra": 1})
			])
			.is_ok()
	);

	let Error = Delete
		.Validate_Args(&[json!("/tmp/a"), json!({"recursive": "yes"})])
		.unwrap_err();

	assert_eq!(
		Error.path,

		vec!["args".to_string(), "[1]".to_string(), "recursive".to_string(),]
	);

	assert_eq!(Error.expected, "boolean");

	assert_eq!(Error.actual, "\"yes\"");

	assert!(Delete.Validate_Args(&[]).is_err());

	assert!(
		Delete
			.Validate_Args(&[json!("/tmp/a"), json!("not an object")])
			.is_ok()
	);

	// file:writeFile accepts every BufferBytes content form and rejects others.
	let Write =
		DescriptorCodec::For("file:writeFile").expect("file:writeFile codec");

	assert_eq!(Write.args.len(), 2);

	for Content in [
		json!("hello"),

		json!([104, 105]),

		json!([0, 1, 255, 256, -1, "dropped"]),

		json!({"buffer": "aGk="}),

		json!({"buffer": "%%% not base64 %%%"}),

		json!({"buffer": [104, 105]}),

		json!({"key": "value"}),

		json!(""),
	] {
		assert!(
			Write.Validate_Args(&[json!("/tmp/a"), Content.clone()]).is_ok(),

			"content {Content} rejected"
		);
	}

	for Bad in [
		json!(true),

		json!(42),

		json!({"buffer": true}),

		json!({"buffer": 42}),

		json!(null),
	] {
		let Error =
			Write.Validate_Args(&[json!("/tmp/a"), Bad.clone()]).unwrap_err();

		assert_eq!(Error.path, vec!["args".to_string(), "[1]".to_string()]);

		assert!(
			Error.expected.contains("buffer"),

			"expected: {}",

			Error.expected
		);

		assert!(Error.message.contains("union"), "message: {}", Error.message);
	}

	// Missing content is a missing required argument at args[1].
	let Error = Write.Validate_Args(&[json!("/tmp/a")]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string(), "[1]".to_string()]);

	assert_eq!(Error.actual, "missing");

	assert!(Error.message.contains("file content"));

	// file:exists ignores extra positional arguments.
	let Exists =
		DescriptorCodec::For("file:exists").expect("file:exists codec");

	assert!(
		Exists
			.Validate_Args(&[json!("/tmp/a"), json!("extra"), json!(99)])
			.is_ok()
	);
}

#[test]
fn Decode_Mode_Validation_Matches_Runtime_Coercion() {

	// Strict validation rejects a non-boolean optional `recursive` field.
	let Delete =
		DescriptorCodec::For("file:delete").expect("file:delete codec");

	let Coerced = vec![json!("/tmp/a"), json!({"recursive":"yes"})];

	let Error = Delete.Validate_Args(&Coerced).unwrap_err();

	assert_eq!(
		Error.path,

		vec!["args".to_string(), "[1]".to_string(), "recursive".to_string()]
	);

	assert_eq!(Error.expected, "boolean");

	// Decode-compatible validation accepts every value for an optional
	// boolean, matching `DecodeArg`'s coercion to `false`.
	for Value in [
		json!(true),

		json!(false),

		json!("yes"),

		json!(42),

		json!(null),

		json!([]),

		json!({"nested": true}),
	] {
		let Args = vec![json!("/tmp/a"), json!({"recursive": Value.clone()})];

		assert!(
			Delete.Validate_Args_For_Decode(&Args).is_ok(),

			"decode mode rejected recursive {Value}"
		);

		assert!(
			Delete.Validate_Args_With(&Args, Validation::Decode).is_ok(),

			"Validation::Decode rejected recursive {Value}"
		);

		assert_eq!(
			Delete.Validate_Args_With(&Args, Validation::Strict).is_ok(),

			Value.is_boolean(),

			"strict mode disagreed for recursive {Value}"
		);
	}

	// Both modes keep required-argument and non-bool shape checks.
	for Mode in [Validation::Strict, Validation::Decode] {
		let Error = Delete.Validate_Args_With(&[], Mode).unwrap_err();

		assert_eq!(Error.actual, "missing");

		assert_eq!(Error.path, vec!["args".to_string(), "[0]".to_string()]);

		let Error = Delete
			.Validate_Args_With(&[json!(42), json!({})], Mode)
			.unwrap_err();

		assert_eq!(Error.path, vec!["args".to_string(), "[0]".to_string()]);

		assert!(Error.expected.contains("fsPath"));
	}

	// Decode mode still rejects invalid required paths and content.
	let Write =
		DescriptorCodec::For("file:writeFile").expect("file:writeFile codec");

	for Bad in [json!(42), json!(true), json!({"buffer": 42})] {
		assert_eq!(
			Write
				.Validate_Args_For_Decode(&vec![json!("/tmp/a"), Bad.clone()])
				.unwrap_err()
				.path,

			vec!["args".to_string(), "[1]".to_string()]
		);
	}

	// Decode mode accepts every BufferBytes content form and URI path.
	for Content in [
		json!("hello"),

		json!([0, 1, 255, 256, -1, "dropped"]),

		json!({"buffer":"aGk="}),

		json!({"buffer":"%%% not base64 %%%"}),

		json!({"buffer":[104, 105]}),

		json!({"key":"value"}),
	] {
		assert!(
			Write
				.Validate_Args_For_Decode(&[
					json!({"fsPath":"/tmp/a","scheme":"file"}),

					Content.clone(),
				])
				.is_ok(),

			"decode mode rejected content {Content}"
		);
	}
}

#[cfg(feature = "ReactorSchema")]
#[test]
fn Canonical_Command_Methods_Share_Descriptor_Shapes() {

	use Reactor::Schema::Mechanism;

	use crate::IPC::{
		ReactorCodecs::Codecs,
		ReactorSchema::Canonical::Canonical,
	};

	let Schema = Canonical::Current();

	let Codecs = Codecs::From_Schema(Schema);

	let mut Compared = 0usize;

	let mut Agreed_Args = 0usize;

	for Command in All::Fn() {
		let Descriptor_Codec =
			DescriptorCodec::For(Command.wire).expect("descriptor codec");

		let Some(Method) = Codecs.find(Command.wire) else {
			continue;
		};

		let Some(Canonical_Descriptor) = Schema.find(Command.wire) else {
			continue;
		};

		if Canonical_Descriptor.mechanism != Mechanism::Descriptor {
			continue;
		}

		assert_eq!(
			Method.params.len(),

			Descriptor_Codec.args.len(),

			"wire {}",

			Command.wire
		);

		for (Param, Arg) in
			Method.params.iter().zip(Descriptor_Codec.args.iter())

		{
			assert_eq!(Param.name, Arg.name, "wire {}", Command.wire);

			assert_eq!(
				Param.shape, Arg.shape,

				"shape mismatch for {} arg {}",

				Command.wire, Arg.name
			);

			assert_eq!(Param.optional, !Arg.required, "wire {}", Command.wire);

			assert!(!Param.rest, "wire {}", Command.wire);
		}

		Compared += 1;

		// Positional-only wires agree on valid and invalid arguments. (The
		// `file:delete` optional field is read from an argument object by the
		// descriptor codec while the canonical signature lists it in
		// declaration order, so only positional-only wires are compared.)
		let Positional_Only = Command
			.args
			.iter()
			.all(|Spec| matches!(Spec.source, ArgSource::ArgumentSource::Positional(_)));

		if !Positional_Only {
			continue;
		}

		let Args = Args_For(Command);

		assert!(
			Descriptor_Codec.Validate_Args(&Args).is_ok(),

			"descriptor codec rejected valid args for {}",

			Command.wire
		);

		if let Err(Error) = Method.Validate_Args(&Args) {
			panic!(
				"method codec rejected valid args for {}: {} (args: {:?})",

				Command.wire, Error, Args
			);
		}

		let First =
			Command.args.first().expect("positional command has an argument");

		if let Some(Bad_Value) = Invalid_Value(First.kind) {
			let mut Bad = Args.clone();

			Place(&mut Bad, First.source, Bad_Value);

			assert!(
				Descriptor_Codec.Validate_Args(&Bad).is_err(),

				"descriptor codec accepted invalid args for {}",

				Command.wire
			);

			assert!(
				Method.Validate_Args(&Bad).is_err(),

				"method codec accepted invalid args for {}",

				Command.wire
			);
		}

		Agreed_Args += 1;
	}

	assert!(Compared > 0, "no canonical command descriptors were compared");

	assert!(Agreed_Args > 0, "no positional-only command wires were compared");
}

use bbtree::unsync::BBTreeSet;
