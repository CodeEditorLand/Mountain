//! # LibraryMountain::IPC::CommandRuntime::Test::FileDecodeCodecValidation: schema-derived validation wired into decode
//!
//! ## Contract
//!
//! - Compiled only with both `ReactorCommands` and `ReactorCodecs`.
//! - `Decode::Validate::Fn` validates all twelve descriptor wires through
//!   `ReactorCodecs::DescriptorCodec::For(wire)` in decode-compatible mode:
//!   valid plain arguments pass, and a wrong-typed required argument or a
//!   missing required argument returns a structured `CodecError` whose path is
//!   the declared `ArgSource` path and whose `expected` is the codec arg's
//!   `Shape::Describe()`.
//! - `Decode::Fn::Fn` stays authoritative for acceptance and error strings:
//!   invalid inputs rejected by the manual decoder still return the exact
//!   existing strings (not the structured codec error), while URI/path objects,
//!   every `BufferBytes` content form and coerced optional booleans decode
//!   successfully with validation active.
//! - `file:delete`'s optional `recursive` field is read from
//!   `arguments[1].recursive` by the `ArgSource`-aware `DescriptorCodec`:
//!   strict validation rejects non-booleans, decode-compatible validation
//!   accepts them, and `Decode::Fn::Fn` still coerces them to `false`.
//! - Dispatch through `Dispatch::Try::Fn` returns the same legacy error strings
//!   for invalid arguments and never executes a handler.
//!
//! ## Limits
//!
//! - The adapter is a post-decode consistency gate: for the twelve current
//!   wires it rejects nothing the manual decoder accepts. It does not run a
//!   second content decode.

use serde_json::{Value, json};

use crate::IPC::{
	CommandDescriptor::{
		All::File as All,
		ArgKind,
		ArgSource,
		ArgSpec,
		CommandDescriptor,
	},
	CommandRuntime::{Command, Decode},
	ReactorCodecs::DescriptorCodec,
	WindServiceHandlers::Shared::Utilities::{
		Path::PathExtraction::Fn::Fn as ExtractPath,
		Wire::BufferBytes::Fn as BufferBytes,
	},
};

/// A valid JSON value for one declared argument kind.
fn Valid_Value(Kind: ArgKind::ArgumentKind) -> Value {
	match Kind {
		ArgKind::ArgumentKind::Path | ArgKind::ArgumentKind::String => {
			json!("/tmp/land codec validation/plain.txt")
		},

		ArgKind::ArgumentKind::JSON => json!({"any": [1, "two", null]}),

		ArgKind::ArgumentKind::Bool => json!(true),

		ArgKind::ArgumentKind::Number => json!(1),

		ArgKind::ArgumentKind::Content => json!("body"),
	}
}

/// A wrong-typed JSON value for one declared argument kind, when one exists.
fn Invalid_Value(Kind: ArgKind::ArgumentKind) -> Option<Value> {
	match Kind {
		ArgKind::ArgumentKind::Path | ArgKind::ArgumentKind::String => {
			Some(json!(42))
		},

		ArgKind::ArgumentKind::JSON => None,

		ArgKind::ArgumentKind::Bool => Some(json!("yes")),

		ArgKind::ArgumentKind::Number => Some(json!("1")),

		ArgKind::ArgumentKind::Content => Some(json!(true)),
	}
}

/// Place one argument value at the position named by `Spec.source`.
fn Place(Args: &mut Vec<Value>, Spec: &ArgSpec::ArgumentSpec, Value: Value) {
	match Spec.source {
		ArgSource::ArgumentSource::Positional(Index) => {
			while Args.len() <= Index {
				Args.push(json!(null));
			}

			Args[Index] = Value;
		},

		ArgSource::ArgumentSource::Field { index, key } => {
			while Args.len() <= index {
				Args.push(json!(null));
			}

			if !Args[index].is_object() {
				Args[index] = json!({});
			}

			Args[index]
				.as_object_mut()
				.expect("object")
				.insert(key.to_string(), Value);
		},

		ArgSource::ArgumentSource::Named(Key) => {
			if Args.is_empty() {
				Args.push(json!({}));
			}

			if !Args[0].is_object() {
				Args[0] = json!({});
			}

			Args[0]
				.as_object_mut()
				.expect("object")
				.insert(Key.to_string(), Value);
		},
	}
}

/// Build valid arguments for every declared argument of `Command`.
fn Args_For(
	Command: &'static CommandDescriptor::CommandDescriptor,
) -> Vec<Value> {
	let mut Args: Vec<Value> = Vec::new();

	for Spec in Command.args {
		Place(&mut Args, Spec, Valid_Value(Spec.kind));
	}

	Args
}

/// The structured error path expected for a value read from `Source`.
fn Expected_Path(Source: ArgSource::ArgumentSource) -> Vec<String> {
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

/// The exact error string the manual decoder returns for `Bad` at `Spec`, or
/// `None` when the manual decoder accepts (coerces) the value.
fn Expected_Invalid_Error(
	Spec: &ArgSpec::ArgumentSpec,

	Bad: &Value,
) -> Option<String> {
	match Spec.kind {
		ArgKind::ArgumentKind::Path => Some(
			"File path must be a string or URI object with path/fsPath field"
				.to_string(),
		),

		ArgKind::ArgumentKind::String => {
			Some(format!("Argument {} must be a string", Spec.name))
		},

		ArgKind::ArgumentKind::JSON => None,

		ArgKind::ArgumentKind::Bool if Spec.required => {
			Some(format!("Argument {} must be a boolean", Spec.name))
		},

		ArgKind::ArgumentKind::Bool => None,

		ArgKind::ArgumentKind::Number => {
			Some(format!("Argument {} must be a number", Spec.name))
		},

		ArgKind::ArgumentKind::Content => Some(BufferBytes(Bad).unwrap_err()),
	}
}

#[test]
fn Adapter_Validates_All_Twelve_Wires_With_Structured_Errors() {
	let Commands = All::Fn();

	assert_eq!(Commands.len(), 12);

	for Command in Commands {
		let Codec = DescriptorCodec::For(Command.wire)
			.unwrap_or_else(|| panic!("no codec for {}", Command.wire));

		let Args = Args_For(Command);

		assert!(
			Decode::Validate::Fn(Command.wire, &Args).is_ok(),
			"adapter rejected valid args for {}: {Args:?}",
			Command.wire
		);

		assert!(
			Codec.Validate_Args(&Args).is_ok(),
			"strict codec rejected valid args for {}",
			Command.wire
		);

		assert!(
			Codec.Validate_Args_For_Decode(&Args).is_ok(),
			"decode codec rejected valid args for {}",
			Command.wire
		);

		for (Index, Spec) in Command.args.iter().enumerate() {
			let Some(Bad) = Invalid_Value(Spec.kind) else {
				continue;
			};

			let Some(Expected_Manual) = Expected_Invalid_Error(Spec, &Bad)
			else {
				// Optional bool coercion: decode-compatible validation
				// accepts it even though strict validation rejects it.
				let mut Coerced = Args.clone();

				Place(&mut Coerced, Spec, Bad.clone());

				assert!(
					Decode::Validate::Fn(Command.wire, &Coerced).is_ok(),
					"adapter rejected coerced arg {} for {}",
					Spec.name,
					Command.wire
				);

				assert!(
					Codec.Validate_Args(&Coerced).is_err(),
					"strict codec accepted non-boolean {} for {}",
					Spec.name,
					Command.wire
				);

				continue;
			};

			let mut Bad_Args = Args.clone();

			Place(&mut Bad_Args, Spec, Bad.clone());

			let Error = Decode::Validate::Fn(Command.wire, &Bad_Args)
				.expect_err("adapter must reject invalid arg");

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

			assert!(
				!Error.actual.is_empty() && !Error.message.is_empty(),
				"wire {} arg {}",
				Command.wire,
				Spec.name
			);

			assert_eq!(
				Error.to_string(),
				format!(
					"at {}: expected {}, got {}: {}",
					Error.Location(),
					Error.expected,
					Error.actual,
					Error.message
				),
				"wire {} arg {}",
				Command.wire,
				Spec.name
			);

			// Decode remains authoritative for the error string.
			let Manual = Decode::Fn::Fn::<Slice::File>(Command.wire, &Bad_Args)
				.expect_err("manual decode must reject invalid arg");

			assert_eq!(
				Manual, Expected_Manual,
				"wire {} arg {}",
				Command.wire, Spec.name
			);

			assert_ne!(
				Manual,
				Error.to_string(),
				"decode error must not be rewritten by validation for {}",
				Command.wire
			);
		}

		for Spec in Command.args {
			if !Spec.required {
				continue;
			}

			let ArgSource::ArgumentSource::Positional(Position) = Spec.source
			else {
				continue;
			};

			let mut Missing = Args.clone();

			Missing.truncate(Position);

			let Error = Decode::Validate::Fn(Command.wire, &Missing)
				.expect_err("adapter must reject missing required arg");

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

			assert_eq!(
				Decode::Fn::Fn::<Slice::File>(Command.wire, &Missing)
					.expect_err("manual decode must reject missing arg"),
				format!("Missing {}", Spec.name),
				"wire {} missing {}",
				Command.wire,
				Spec.name
			);
		}
	}
}

#[test]
fn Adapter_Accepts_URI_Paths_And_Coerced_Optional_Bool() {
	let Delete =
		DescriptorCodec::For("file:delete").expect("file:delete codec");

	let Dir = "/tmp/land codec validation/delete dir";

	// The optional `recursive` field is located by `ArgSource::Field` at
	// `arguments[1].recursive`, not by declaration-order position.
	assert_eq!(
		Delete.args[1].source,
		crate::IPC::ReactorCodecs::DescriptorArgumentSource::Field {
			index: 1,
			key: "recursive",
		}
	);

	for Value in [
		json!(true),
		json!(false),
		json!("yes"),
		json!(42),
		json!(null),
		json!([]),
		json!({"nested": true}),
	] {
		let Args = vec![json!(Dir), json!({"recursive": Value.clone()})];

		assert!(
			Decode::Validate::Fn(
				Store::Foundation::Vocabulary::IPC::File::Delete::Const,
				&Args
			)
			.is_ok(),
			"adapter rejected coerced recursive {Value}"
		);

		assert_eq!(
			Delete.Validate_Args(&Args).is_ok(),
			Value.is_boolean(),
			"strict codec disagreed for recursive {Value}"
		);

		match Decode::Fn::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Delete::Const,
			&Args,
		)
		.unwrap_or_else(|Error| {
			panic!("decode rejected coerced recursive {Value}: {Error}")
		})
		.unwrap_or_else(|| panic!("delete must decode recursive {Value}"))
		{
			Command::File::Delete { recursive, .. } => {
				assert_eq!(
					recursive,
					Value.as_bool().unwrap_or(false),
					"recursive {Value}"
				);
			},

			Other => panic!("expected Delete, got {Other:?}"),
		}
	}

	for Second in [json!("not-an-object"), json!(42), json!(null)] {
		let Args = vec![json!(Dir), Second.clone()];

		assert!(
			Decode::Validate::Fn(
				Store::Foundation::Vocabulary::IPC::File::Delete::Const,
				&Args
			)
			.is_ok(),
			"adapter rejected non-object second arg {Second}"
		);

		match Decode::Fn::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Delete::Const,
			&Args,
		)
		.unwrap()
		.unwrap()
		{
			Command::File::Delete { recursive, .. } => {
				assert!(!recursive, "second arg {Second}");
			},

			Other => panic!("expected Delete, got {Other:?}"),
		}
	}

	// URI-like path objects pass the adapter and still decode through
	// `PathExtraction`.
	for Replacement in [
		json!({"fsPath":"C:\\land codec validation\\file.txt","scheme":"file"}),
		json!({"path":"/tmp/land codec validation/file.txt","scheme":"file"}),
		json!({"external":"file:///tmp/land%20codec%20validation/file.txt"}),
	] {
		for Wire in [
			Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
			Store::Foundation::Vocabulary::IPC::File::Stat::Const,
			Store::Foundation::Vocabulary::IPC::File::Exists::Const,
			Store::Foundation::Vocabulary::IPC::File::Realpath::Const,
			Store::Foundation::Vocabulary::IPC::File::Readdir::Const,
			Store::Foundation::Vocabulary::IPC::File::Mkdir::Const,
			Store::Foundation::Vocabulary::IPC::File::Delete::Const,
		] {
			let Args = vec![Replacement.clone()];

			assert!(
				Decode::Validate::Fn(Wire, &Args).is_ok(),
				"adapter rejected URI path {Replacement} for {Wire}"
			);

			assert_eq!(
				Decode::Fn::Fn::<Slice::File>(Wire, &Args)
					.unwrap_or_else(|Error| {
						panic!("decode rejected URI path for {Wire}: {Error}")
					})
					.unwrap_or_else(|| panic!("{Wire} must decode URI path"))
					.path(),
				ExtractPath(&Replacement).unwrap()
			);
		}
	}
}

#[test]
fn Adapter_Accepts_All_BufferBytes_Content_Forms() {
	let Wire = Store::Foundation::Vocabulary::IPC::File::Write_File::Const;

	let Codec = DescriptorCodec::For(Wire).expect("writeFile codec");

	let Plain = "/tmp/land codec validation/write.txt";

	let Good = [
		json!("hello UTF-8 \u{00e9}"),
		json!([0, 1, 255]),
		json!([0, 1, 255, 256, -1, "dropped"]),
		json!([]),
		json!({ "buffer": [9, 8, 7] }),
		json!({ "buffer": [true, "dropped", 256] }),
		json!({ "buffer": "aGk=" }),
		json!({ "buffer": "%%% not base64 %%%" }),
		json!({ "key": "value" }),
		json!(""),
	];

	for Content in Good {
		let Args = vec![json!(Plain), Content.clone()];

		assert!(
			Decode::Validate::Fn(Wire, &Args).is_ok(),
			"adapter rejected content {Content}"
		);

		assert!(
			Codec.Validate_Args(&Args).is_ok(),
			"strict codec rejected content {Content}"
		);

		let Expected = BufferBytes(&Content).expect("content decodes");

		match Decode::Fn::Fn::<Slice::File>(Wire, &Args)
			.unwrap_or_else(|Error| {
				panic!("decode rejected content {Content}: {Error}")
			})
			.unwrap_or_else(|| {
				panic!("writeFile must decode content {Content}")
			}) {
			Command::File::WriteFile { content, .. } => {
				assert_eq!(content, Expected, "content {Content}");
			},

			Other => panic!("expected WriteFile, got {Other:?}"),
		}
	}

	for Bad in [
		json!(42),
		json!(true),
		json!(null),
		json!({ "buffer": 42 }),
		json!({ "buffer": true }),
		json!({ "buffer": null }),
	] {
		let Args = vec![json!(Plain), Bad.clone()];

		let Error = Decode::Validate::Fn(Wire, &Args)
			.expect_err("adapter must reject invalid content");

		assert_eq!(Error.path, vec!["args".to_string(), "[1]".to_string()]);

		assert_eq!(Error.expected, Codec.args[1].shape.Describe());

		assert!(
			Error.expected.contains("buffer"),
			"expected: {}",
			Error.expected
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Wire, &Args)
				.expect_err("manual decode must reject invalid content"),
			BufferBytes(&Bad).unwrap_err(),
			"content {Bad}"
		);
	}
}

#[test]
fn Adapter_Is_A_Noop_For_Unsupported_Wires() {
	for Wire in [
		"",
		"file:read",
		"file:write",
		"file:readBinary",
		"file:writeBinary",
		"file:renameFileAtomic",
		"file:notACommand",
	] {
		assert!(DescriptorCodec::For(Wire).is_none(), "wire {Wire}");

		assert!(
			Decode::Validate::Fn(Wire, &[json!(42)]).is_ok(),
			"adapter must not validate unknown wire {Wire}"
		);
	}
}

#[test]
fn Dispatch_With_Codecs_Returns_Legacy_Errors_Without_Dispatching() {
	super::Support::Run(async {
		let Read = Store::Foundation::Vocabulary::IPC::File::Read_File::Const;

		let Write = Store::Foundation::Vocabulary::IPC::File::Write_File::Const;

		// The adapter rejects the same inputs structurally...
		assert!(
			Decode::Validate::Fn(Read, &[json!(42)]).is_err(),
			"adapter must reject numeric path"
		);

		assert!(
			Decode::Validate::Fn(Write, &[json!("/tmp/a"), json!(42)]).is_err(),
			"adapter must reject numeric content"
		);

		// ...while dispatch answers with the existing manual-decode strings
		// and never reaches a handler.
		assert_eq!(
			crate::IPC::CommandRuntime::Dispatch::Try::Fn::<Slice::File>(
				Read,
				&[]
			)
			.await,
			Some(Err("Missing file path".to_string()))
		);

		assert_eq!(
			crate::IPC::CommandRuntime::Dispatch::Try::Fn::<Slice::File>(Read, &[json!(42)])
				.await,

			Some(Err(
				"File path must be a string or URI object with path/fsPath field"
					.to_string()
			))
		);

		assert_eq!(
			crate::IPC::CommandRuntime::Dispatch::Try::Fn::<Slice::File>(
				Write,
				&[
					json!("/tmp/land codec validation/never-written.txt"),
					json!(42)
				]
			)
			.await,
			Some(Err("File content must be a string or VSBuffer".to_string()))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;
