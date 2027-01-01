//! # LibraryMountain::IPC::ReactorCodecs::Test::DomainDescriptorCodecs: the 161 domain command wires
//!
//! ## Contract
//!
//! - `DescriptorCodec::All()` includes one codec per row of
//!   `CommandDescriptor::All::Domain::Fn()` in ascending wire order,
//!   merged with the `ReactorCommands` file rows when that feature is also
//!   enabled (161 domain rows alone, 173 rows with both).
//! - `DescriptorCodec::For(wire)` returns the same codec for every domain wire
//!   and `None` for unknown wires.
//! - Argument names, required flags, sources and shapes match the declared
//!   domain `ArgSpec` rows through the shared `ArgKind` shape mapping: `Path`
//!   -> URI-like union, `String` -> `String`, `JSON` -> `Any`, `Bool` ->
//!   `Boolean`, `Number` -> `Number`, `Content` -> the `BufferBytes` union.
//! - For every domain wire, generated valid arguments validate; a wrong type at
//!   a declared source fails with the structured source path; missing required
//!   arguments fail with `actual = "missing"`; extra positional arguments are
//!   ignored.
//! - `Validation::Decode` / `Validate_Args_For_Decode` accept every value for
//!   an optional boolean argument (runtime coercion to `false`) while strict
//!   `Validate_Args` still rejects non-booleans there.
//! - Results are `Any` and accept every JSON value.
//!
//! ## Limits
//!
//! - No handler is executed and no production decoder is invoked.


use Reactor::Codec::Shape;

use serde_json::{Map, Value, json};

use crate::IPC::{
	ReactorCodecs::{
		DescriptorArgumentSource,
		DescriptorCodec,
		Shape_For_Domain_ArgKind,
		Validation,
	},
	CommandDescriptor::{
		All::Domain as Domain_All,
		ArgKind,
		ArgSource,
		CommandDescriptor,
	},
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
fn All_Domain_Wires_Have_Descriptor_Codecs_In_The_Central_Table() {

	let Commands = Domain_All::Fn();

	assert!(
		!Commands.is_empty(),

		"domain descriptor table must declare at least one command"
	);

	let Codecs = DescriptorCodec::All();

	let Wires:Vec<&str> =
		Codecs.iter().map(|Codec| Codec.wire.as_str()).collect();

	let mut Expected:Vec<&str> =
		Commands.iter().map(|Command| Command.wire).collect();

	#[cfg(feature = "ReactorCommands")]
	Expected.extend(
		crate::IPC::CommandDescriptor::All::File::Fn()
			.iter()
			.map(|Command| Command.wire),
	);

	Expected.sort_unstable();

	assert_eq!(Codecs.len(), Expected.len());

	assert_eq!(Wires, Expected);

	let Unique:BBTreeSet<&str> = Wires.iter().copied().collect();

	assert_eq!(Unique.len(), Wires.len());

	for Window in Wires.windows(2) {
		assert!(
			Window[0] < Window[1],

			"wires not strictly ascending: {Window:?}"
		);
	}

	for Command in Commands {
		let Found = DescriptorCodec::For(Command.wire)
			.unwrap_or_else(|| panic!("no codec for {}", Command.wire));

		assert_eq!(
			&Found,

			Codecs
				.iter()
				.find(|Codec| Codec.wire == Command.wire)
				.unwrap_or_else(|| {
					panic!(
						"{} missing from DescriptorCodec::All()",

						Command.wire
					)
				}),

			"wire {}",

			Command.wire
		);

		assert_eq!(Found.args.len(), Command.args.len());

		assert_eq!(Found.result, Shape::Any);

		assert_eq!(Found.result_layout, Command.result_layout);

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
				Found.Validate_Result(&Value).is_ok(),

				"wire {}",

				Command.wire
			);
		}

		for (Arg, Spec) in Found.args.iter().zip(Command.args.iter()) {
			assert_eq!(Arg.name, Spec.name, "wire {}", Command.wire);

			assert_eq!(Arg.required, Spec.required, "wire {}", Command.wire);

			assert_eq!(
				Arg.source,

				DescriptorArgumentSource::From_Domain_ArgSource(Spec.source),

				"wire {}",

				Command.wire
			);

			assert_eq!(
				Arg.shape,

				Shape_For_Domain_ArgKind(Spec.kind),

				"wire {} arg {}",

				Command.wire,

				Spec.name
			);
		}
	}

	assert_eq!(DescriptorCodec::For("no:such:wire"), None);

	assert_eq!(DescriptorCodec::For(""), None);

	assert_eq!(DescriptorCodec::For("file:notACommand"), None);
}

#[test]
fn Domain_Arg_Kind_Shapes_Match_The_Shared_Mapping() {

	assert_eq!(Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::String), Shape::String);

	assert_eq!(Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::JSON), Shape::Any);

	assert_eq!(Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Bool), Shape::Boolean);

	assert_eq!(Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Number), Shape::Number);

	let Path = Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Path);

	for Good in [
		json!("/tmp/example"),

		json!({"fsPath":"C:\\example"}),

		json!({"path":"/tmp/example","scheme":"file"}),

		json!({"external":"file:///tmp/example"}),

		json!({"fsPath":"/tmp/a","path":"/tmp/a","scheme":"file"}),
	] {
		assert!(Path.Validate(&Good).is_ok(), "path {Good} rejected");
	}

	for Bad in [
		json!(42),

		json!({}),

		json!({"path":42}),

		json!({"fsPath":true}),

		json!({"external":[]}),
	] {
		assert!(Path.Validate(&Bad).is_err(), "path {Bad} accepted");
	}

	let Content = Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Content);

	for Good in [
		json!("hello"),

		json!([104, 105]),

		json!([0, 1, 255, 256, -1, "dropped"]),

		json!({"buffer": "aGk="}),

		json!({"buffer": [104, 105]}),

		json!({"key": "value"}),

		json!(""),
	] {
		assert!(Content.Validate(&Good).is_ok(), "content {Good} rejected");
	}

	for Bad in [
		json!(true),

		json!(42),

		json!({"buffer": true}),

		json!({"buffer": 42}),

		json!({"buffer": null}),

		json!(null),
	] {
		assert!(Content.Validate(&Bad).is_err(), "content {Bad} accepted");
	}

	// With the file table compiled in, both `ArgKind` enums map onto exactly
	// the same shapes.
	#[cfg(feature = "ReactorCommands")]
	{
		use crate::IPC::{
			ReactorCodecs::Shape_For_ArgKind,
			CommandDescriptor::ArgKind as File_ArgKind,
		};

		for (Domain, File) in [
			(ArgKind::ArgumentKind::Path, File_ArgKind::ArgumentKind::Path),

			(ArgKind::ArgumentKind::String, File_ArgKind::ArgumentKind::String),

			(ArgKind::ArgumentKind::JSON, File_ArgKind::ArgumentKind::JSON),

			(ArgKind::ArgumentKind::Bool, File_ArgKind::ArgumentKind::Bool),

			(ArgKind::ArgumentKind::Number, File_ArgKind::ArgumentKind::Number),

			(ArgKind::ArgumentKind::Content, File_ArgKind::ArgumentKind::Content),
		] {
			assert_eq!(
				Shape_For_Domain_ArgKind(Domain),

				Shape_For_ArgKind(File),

				"kind {Domain:?}"
			);
		}
	}
}

#[test]
fn Validate_Args_Accepts_Valid_And_Rejects_Invalid_For_Every_Domain_Wire() {

	for Command in Domain_All::Fn() {
		let Codec = DescriptorCodec::For(Command.wire)
			.unwrap_or_else(|| panic!("codec for {}", Command.wire));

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
fn Decode_Mode_Validation_Matches_Runtime_Coercion_For_Domain_Bool() {

	// `terminal:show` declares an optional `preserve_focus` Bool at args[1].
	let Show =
		DescriptorCodec::For("terminal:show").expect("terminal:show codec");

	assert_eq!(Show.args.len(), 2);

	assert_eq!(Show.args[1].shape, Shape::Boolean);

	assert!(!Show.args[1].required);

	for Value in [
		json!(true),

		json!(false),

		json!("yes"),

		json!(42),

		json!(null),

		json!([]),

		json!({"nested": true}),
	] {
		let Args = vec![json!(5), Value.clone()];

		assert!(
			Show.Validate_Args_For_Decode(&Args).is_ok(),

			"decode mode rejected preserve_focus {Value}"
		);

		assert!(
			Show.Validate_Args_With(&Args, Validation::Decode).is_ok(),

			"Validation::Decode rejected preserve_focus {Value}"
		);

		assert_eq!(
			Show.Validate_Args_With(&Args, Validation::Strict).is_ok(),

			Value.is_boolean(),

			"strict mode disagreed for preserve_focus {Value}"
		);
	}

	for Mode in [Validation::Strict, Validation::Decode] {
		let Error = Show
			.Validate_Args_With(&[json!("not-a-number")], Mode)
			.unwrap_err();

		assert_eq!(Error.path, vec!["args".to_string(), "[0]".to_string()]);

		assert_eq!(Error.expected, "number");
	}

	// `progress:begin` declares an optional `cancellable` Bool at args[2].
	let Begin =
		DescriptorCodec::For("progress:begin").expect("progress:begin codec");

	assert_eq!(Begin.args.len(), 3);

	assert!(Begin.args[2].shape == Shape::Boolean && !Begin.args[2].required);

	assert!(
		Begin
			.Validate_Args_For_Decode(&[
				json!("notification"),

				json!("title"),

				json!(7),
			])
			.is_ok()
	);

	assert!(
		Begin
			.Validate_Args(&[json!("notification"), json!("title"), json!(7)])
			.is_err()
	);
}

use bbtree::unsync::BBTreeSet;
