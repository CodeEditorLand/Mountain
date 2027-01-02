//! # LibraryMountain::IPC::CommandRuntime::Test::FileDecodeCodecParity: decode behavior with and without `ReactorCodecs`
//!
//! ## Contract
//!
//! - Compiled under `ReactorCommands` alone and together with `ReactorCodecs`;
//!   every assertion holds in both configurations, so the matrix is the
//!   feature-off and feature-on parity gate.
//! - For all twelve descriptor wires: valid positional/field arguments decode
//!   to a command whose wire matches; undeclared extra positional arguments are
//!   ignored; a wrong-typed declared argument returns the exact existing
//!   manual-decode error string; a missing required argument returns `"Missing
//!   <name>"`.
//! - Every `Path` argument accepts plain strings and `fsPath`, `path` and `file://`
//!   `external` URI objects and decodes to `PathExtraction::Fn::Fn`'s result.
//! - `file:writeFile` content accepts every `BufferBytes::Fn` shape (including
//!   mixed arrays, invalid base64 text and objects without `buffer`) and its
//!   invalid inputs return `BufferBytes::Fn`'s exact error strings.
//! - `file:delete` reads the optional `recursive` field from `arguments[1]`
//!   with the handler's coercion: only a boolean `true` is true; any other
//!   value, non-object argument or absent field decodes as `false`.
//!
//! ## Limits
//!
//! - Only the decode boundary is exercised; no filesystem handler runs.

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
	WindServiceHandlers::Shared::Utilities::{
		Path::PathExtraction::Fn::Fn as ExtractPath,
		Wire::BufferBytes::Fn as BufferBytes,
	},
};

/// A valid JSON value for one declared argument kind.
fn Valid_Value(Kind: ArgKind::ArgumentKind) -> Value {
	match Kind {
		ArgKind::ArgumentKind::Path | ArgKind::ArgumentKind::String => {
			json!("/tmp/land codec parity/plain.txt")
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

/// The decoded path fields of a command in declaration order.
fn Paths(Command: &Command::File::Enum) -> Vec<String> {
	match Command {
		Command::File::ReadFile { path }
		| Command::File::Stat { path }
		| Command::File::ReadDir { path }
		| Command::File::Exists { path }
		| Command::File::Realpath { path }
		| Command::File::Mkdir { path } => vec![path.clone()],

		Command::File::WriteFile { path, .. } => vec![path.clone()],

		Command::File::Delete { path, .. } => vec![path.clone()],

		Command::File::Rename { source, target }
		| Command::File::Move { source, target }
		| Command::File::Copy { source, target }
		| Command::File::CloneFile { source, target } => {
			vec![source.clone(), target.clone()]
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
fn All_Twelve_Wires_Decode_Valid_And_Preserve_Invalid_Errors() {
	let Commands = All::Fn();

	assert_eq!(Commands.len(), 12);

	for Command in Commands {
		let Args = Args_For(Command);

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Command.wire, &Args)
				.unwrap_or_else(|Error| {
					panic!("valid args rejected for {}: {Error}", Command.wire)
				})
				.unwrap_or_else(|| panic!("{} must decode", Command.wire))
				.wire(),
			Command.wire
		);

		// Undeclared extra positional arguments are ignored, matching the
		// manual decoder and the descriptor codec.
		let mut Extra = Args.clone();

		Extra.push(json!("extra"));

		Extra.push(json!(99));

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Command.wire, &Extra)
				.unwrap_or_else(|Error| {
					panic!("extra args rejected for {}: {Error}", Command.wire)
				})
				.unwrap_or_else(|| {
					panic!("{} must decode with extras", Command.wire)
				})
				.wire(),
			Command.wire
		);

		// A wrong-typed declared argument returns the existing error string.
		for Spec in Command.args {
			let Some(Bad) = Invalid_Value(Spec.kind) else {
				continue;
			};

			let Some(Expected) = Expected_Invalid_Error(Spec, &Bad) else {
				// Optional bool coercion: manual decode accepts any value.
				let mut Coerced = Args.clone();

				Place(&mut Coerced, Spec, Bad);

				assert_eq!(
					Decode::Fn::Fn::<Slice::File>(Command.wire, &Coerced)
						.unwrap_or_else(|Error| {
							panic!(
								"coerced arg rejected for {} ({}): {Error}",
								Command.wire, Spec.name
							)
						})
						.unwrap_or_else(|| {
							panic!("{} must decode coerced", Command.wire)
						})
						.wire(),
					Command.wire
				);

				continue;
			};

			let mut Bad_Args = Args.clone();

			Place(&mut Bad_Args, Spec, Bad.clone());

			assert_eq!(
				Decode::Fn::Fn::<Slice::File>(Command.wire, &Bad_Args)
					.expect_err("invalid arg must fail"),
				Expected,
				"wire {} arg {} value {Bad}",
				Command.wire,
				Spec.name
			);
		}

		// A missing required argument returns `"Missing <name>"`.
		for Spec in Command.args {
			if !Spec.required {
				continue;
			}

			let ArgSource::ArgumentSource::Positional(Index) = Spec.source
			else {
				continue;
			};

			let mut Missing = Args.clone();

			Missing.truncate(Index);

			assert_eq!(
				Decode::Fn::Fn::<Slice::File>(Command.wire, &Missing)
					.expect_err("missing arg must fail"),
				format!("Missing {}", Spec.name),
				"wire {} missing arg at {Index}",
				Command.wire
			);
		}
	}
}

#[test]
fn URI_And_Path_Objects_Decode_For_Every_Path_Argument() {
	let Replacements = [
		json!({"fsPath":"C:\\land codec parity\\file.txt","scheme":"file"}),
		json!({"path":"/tmp/land codec parity/file.txt","scheme":"file"}),
		json!({"external":"file:///tmp/land%20codec%20parity/file.txt"}),
		json!({"fsPath":"/tmp/land codec parity/file.txt","path":"/ignored"}),
	];

	for Command in All::Fn() {
		let Base = Args_For(Command);

		let mut Path_Ordinal = 0usize;

		for Spec in Command.args {
			if Spec.kind != ArgKind::ArgumentKind::Path {
				continue;
			}

			for Replacement in &Replacements {
				let mut Args = Base.clone();

				Place(&mut Args, Spec, Replacement.clone());

				assert_eq!(
					Paths(
						&Decode::Fn::Fn::<Slice::File>(Command.wire, &Args)
							.unwrap_or_else(|Error| {
								panic!(
									"URI path rejected for {} ({}): {Error}",
									Command.wire, Spec.name
								)
							})
							.unwrap_or_else(|| {
								panic!("{} must decode URI path", Command.wire)
							})
					)[Path_Ordinal],
					ExtractPath(Replacement).unwrap_or_else(|Error| {
						panic!("replacement must be a valid path: {Error}")
					}),
					"wire {} arg {} replacement {Replacement}",
					Command.wire,
					Spec.name
				);
			}

			Path_Ordinal += 1;
		}
	}
}

#[test]
fn WriteFile_Content_Variants_Match_BufferBytes() {
	let Wire = Store::Foundation::Vocabulary::IPC::File::Write_File::Const;

	let Plain = "/tmp/land codec parity/write.txt";

	let Shapes = [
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

	for Content in Shapes {
		let Expected = BufferBytes(&Content).expect("content shape decodes");

		match Decode::Fn::Fn::<Slice::File>(
			Wire,
			&[json!(Plain), Content.clone()],
		)
		.unwrap_or_else(|Error| {
			panic!("writeFile content {Content} rejected: {Error}")
		})
		.unwrap_or_else(|| panic!("writeFile must decode content {Content}"))
		{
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
		let Expected = BufferBytes(&Bad).unwrap_err();

		assert_eq!(
			Decode::Fn::Fn::<Slice::File>(Wire, &[json!(Plain), Bad.clone()])
				.expect_err("invalid content must fail"),
			Expected,
			"content {Bad}"
		);
	}
}

#[test]
fn Delete_Recursive_Field_Coercion_Is_Unchanged() {
	let Dir = "/tmp/land codec parity/delete dir";

	for (Arguments, Expected) in [
		(vec![json!(Dir)], false),
		(vec![json!(Dir), json!({})], false),
		(vec![json!(Dir), json!({ "recursive": true })], true),
		(vec![json!(Dir), json!({ "recursive": false })], false),
		(vec![json!(Dir), json!({ "recursive": "yes" })], false),
		(vec![json!(Dir), json!({ "recursive": 42 })], false),
		(vec![json!(Dir), json!({ "recursive": null })], false),
		(vec![json!(Dir), json!("not-an-object")], false),
		(vec![json!(Dir), json!(42)], false),
	] {
		match Decode::Fn::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Delete::Const,
			&Arguments,
		)
		.unwrap_or_else(|Error| {
			panic!("delete args {Arguments:?} rejected: {Error}")
		})
		.unwrap_or_else(|| panic!("delete must decode {Arguments:?}"))
		{
			Command::File::Delete { path, recursive } => {
				assert_eq!(path, ExtractPath(&json!(Dir)).unwrap());

				assert_eq!(recursive, Expected, "arguments {Arguments:?}");
			},

			Other => panic!("expected Delete, got {Other:?}"),
		}
	}
}

#[test]
fn Unsupported_Wires_Still_Decode_To_None() {
	for Wire in [
		"",
		"file:read",
		"file:write",
		"file:readBinary",
		"file:writeBinary",
		"file:renameFileAtomic",
		"file:notACommand",
	] {
		assert!(
			matches!(
				Decode::Fn::Fn::<Slice::File>(
					Wire,
					&[json!("/tmp/land codec parity/any")]
				),
				Ok(None)
			),
			"wire {Wire} must not decode in ReactorCommands"
		);
	}
}

#[test]
fn Dispatch_Invalid_Args_Preserve_Errors_Without_Running_Handlers() {
	super::Support::Run(async {
		let Read = Store::Foundation::Vocabulary::IPC::File::Read_File::Const;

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
				Store::Foundation::Vocabulary::IPC::File::Write_File::Const,
				&[json!("/tmp/land codec parity/never-written.txt"), json!(42)]
			)
			.await,
			Some(Err("File content must be a string or VSBuffer".to_string()))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;
