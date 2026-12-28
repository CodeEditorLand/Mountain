//! # LibraryMountain::IPC::ReactorDomainCommands::Decode::Validate::Test: codec validation for domain decode
//!
//! ## Contract
//!
//! - Compiled only with `ReactorCodecs` and `ReactorDomainCommands` (the
//!   adapter module exists only under `ReactorCodecs`).
//! - `Validate::Fn` validates every compiled domain wire (the 102
//!   descriptor-match rows plus the 59 `Remaining::Decode` rows) through the
//!   central `ReactorCodecs::DescriptorCodec` table: `Codec_For(wire)` is
//!   exactly `DescriptorCodec::For(wire)`, which derives every domain row from
//!   `ReactorDomainCommands::Descriptor::All::Fn()` with no local fallback.
//!   Valid arguments pass, and a wrong-typed or missing declared argument
//!   returns a structured `CodecError` whose path is the declared `ArgSource`
//!   path and whose `expected` is the codec arg's `Shape::Describe()`.
//! - `DescriptorCodec::All()` contains every compiled domain row plus the
//!   twelve `ReactorCommands` file rows when that feature is also enabled, in
//!   strictly ascending wire order. Counts are derived from the live tables,
//!   not hand-listed, so new descriptor rows are covered automatically.
//! - `Decode::Fn::Fn` stays authoritative for acceptance and error strings:
//!   manual errors keep their exact strings, optional booleans coerce to
//!   `false`, extra trailing arguments are ignored, optional absent slots use
//!   the manual defaults, and `JSON` slots accept `null` and arbitrary values.
//! - A drift test generates candidate argument vectors for every wire and
//!   asserts that every vector the manual decoder accepts is also accepted by
//!   the codec (codec-accepted is a superset of manual decode), so validation
//!   can never turn a previously valid domain command into an error.
//!
//! ## Limits
//!
//! - The generated matrix covers representative JSON kinds (null, booleans,
//!   numbers, strings, arrays, objects), prefixes for absent slots and extra
//!   trailing values, not every possible JSON document.
//! - Feature-off behavior is the manual path compiled without this module;
//!   `Decode::Test` repeats the manual decode assertions in both feature
//!   configurations.

use serde_json::{Value, json};

use crate::IPC::{
	ReactorCodecs::DescriptorCodec,
	ReactorDomainCommands::{
		Command,
		Descriptor::{All, ArgKind, ArgSource, ArgSpec, CommandDescriptor},
	},
	WindServiceHandlers::Shared::Utilities::{
		Path::PathExtraction::Fn::Fn as ExtractPath,
		Wire::BufferBytes::Fn as BufferBytes,
	},
};

use super::{super::Fn::Fn as Decode_Fn, Codec_For, Fn as Validate_Fn};

/// A valid JSON value for one declared argument kind.
fn Valid_Value(Kind:ArgKind::Enum) -> Value {

	match Kind {
		ArgKind::Enum::Path => {
			json!("/tmp/land domain codec validation/plain.txt")
		},

		ArgKind::Enum::String => json!("land-codec-validation"),

		ArgKind::Enum::JSON => json!({"any":[1, "two", null]}),

		ArgKind::Enum::Bool => json!(true),

		ArgKind::Enum::Number => json!(1),

		ArgKind::Enum::Content => json!("body"),
	}
}

/// A wrong-typed JSON value for one declared argument kind, when one exists.
fn Invalid_Value(Kind:ArgKind::Enum) -> Option<Value> {

	match Kind {
		ArgKind::Enum::Path | ArgKind::Enum::String => Some(json!(42)),

		ArgKind::Enum::JSON => None,

		ArgKind::Enum::Bool => Some(json!("yes")),

		ArgKind::Enum::Number => Some(json!("1")),

		ArgKind::Enum::Content => Some(json!(true)),
	}
}

/// Place one argument value at the position named by `Spec.source`.
fn Place(Args:&mut Vec<Value>, Spec:&ArgSpec::Struct, Value:Value) {

	match Spec.source {
		ArgSource::Enum::Positional(Index) => {
			while Args.len() <= Index {
				Args.push(json!(null));
			}

			Args[Index] = Value;
		},

		ArgSource::Enum::Field { index, key } => {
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

		ArgSource::Enum::Named(Key) => {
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
fn Args_For(Command:&'static CommandDescriptor::Struct) -> Vec<Value> {

	let mut Args:Vec<Value> = Vec::new();

	for Spec in Command.args {
		Place(&mut Args, Spec, Valid_Value(Spec.kind));
	}

	Args
}

/// The structured error path expected for a value read from `Source`.
fn Expected_Path(Source:ArgSource::Enum) -> Vec<String> {

	match Source {
		ArgSource::Enum::Positional(Index) => {
			vec!["args".to_string(), format!("[{Index}]")]
		},

		ArgSource::Enum::Named(Key) => {
			vec!["args".to_string(), "[0]".to_string(), Key.to_string()]
		},

		ArgSource::Enum::Field { index, key } => {
			vec!["args".to_string(), format!("[{index}]"), key.to_string()]
		},
	}
}

/// The exact error string the manual decoder returns for `Bad` at `Spec`, or
/// `None` when the manual decoder accepts (coerces) the value.
fn Expected_Manual_Error(Spec:&ArgSpec::Struct, Bad:&Value) -> Option<String> {

	match Spec.kind {
		ArgKind::Enum::Path => Some(ExtractPath(Bad).unwrap_err()),

		ArgKind::Enum::String => {
			Some(format!("Argument {} must be a string", Spec.name))
		},

		ArgKind::Enum::JSON => None,

		ArgKind::Enum::Bool if Spec.required => {
			Some(format!("Argument {} must be a boolean", Spec.name))
		},

		ArgKind::Enum::Bool => None,

		ArgKind::Enum::Number => {
			Some(format!("Argument {} must be a number", Spec.name))
		},

		ArgKind::Enum::Content => Some(BufferBytes(Bad).unwrap_err()),
	}
}

/// The handler error string `Remaining::Decode` returns for a required leading
/// `String` slot, or `None` for a row decoded by the descriptor-driven match.
fn Remaining_Manual_Error(Wire:&str, Spec:&ArgSpec::Struct) -> Option<String> {

	let ArgSource::Enum::Positional(Position) = Spec.source else {
		return None;
	};

	let Error = match (Wire, Position) {
		("commands:execute", 0) | ("commands:executeCommand", 0) => {
			"commands:execute requires string command_id as first argument"
		},

		("decorations:clear", 0) => "decorations:clear requires uri",

		("decorations:set", 0) => "decorations:set requires uri",

		("keybinding:add", 0) => "keybinding:add requires commandID",

		("keybinding:add", 1) => "keybinding:add requires keybinding",

		("keybinding:lookup", 0) => "keybinding:lookup requires commandID",

		("keybinding:remove", 0) => "keybinding:remove requires commandID",

		("keybinding:resolve", 0) => {
			"keybinding:resolve requires a key expression"
		},

		("themes:set", 0) => "themes:set requires themeID as first argument",

		_ => return None,
	};

	Some(Error.to_string())
}

/// Asserts that `Wire` accepts `Args` with validation active and returns the
/// decoded command.
fn Accepts(Wire:&str, Args:&[Value]) -> Command::Enum {

	assert!(
		Validate_Fn(Wire, Args).is_ok(),

		"codec rejected handler form for {Wire}: {Args:?}"
	);

	Decode_Fn(Wire, Args)
		.unwrap_or_else(|Error| {
			panic!("decode rejected handler form for {Wire}: {Error}")
		})
		.unwrap_or_else(|| panic!("{Wire} must decode"))
}

/// Representative candidate argument vectors for one descriptor row.
fn Candidate_Args(
	Command:&'static CommandDescriptor::Struct,
) -> Vec<Vec<Value>> {

	let Valid = Args_For(Command);

	let mut Candidates:Vec<Vec<Value>> = Vec::new();

	for Count in 0..=Command.args.len() {
		let mut Prefix = Valid.clone();

		Prefix.truncate(Count);

		Candidates.push(Prefix);
	}

	Candidates.push(Valid.clone());

	for Extra in [
		json!(42),

		json!("extra"),

		json!(null),

		json!({"extra":true}),

		json!([1, 2]),
	] {
		let mut With_Extra = Valid.clone();

		With_Extra.push(Extra);

		Candidates.push(With_Extra);
	}

	for Spec in Command.args {
		for Bad in [
			json!(null),

			json!(true),

			json!(false),

			json!(0),

			json!(-1),

			json!(1.5),

			json!(42),

			json!(""),

			json!("text"),

			json!([]),

			json!([1, 2]),

			json!({}),

			json!({"a":1}),
		] {
			let mut Replaced = Valid.clone();

			Place(&mut Replaced, Spec, Bad.clone());

			Candidates.push(Replaced);
		}
	}

	Candidates
}

#[test]
fn Adapter_Validates_All_Domain_Wires_With_Structured_Errors() {

	let Commands = All::Fn();

	assert!(
		Commands.len() >= 161,

		"domain descriptor table unexpectedly shrank: {}",

		Commands.len()
	);

	for Command in Commands {
		let Codec = Codec_For(Command.wire)
			.unwrap_or_else(|| panic!("no codec for {}", Command.wire));

		assert_eq!(Codec.wire, Command.wire);

		assert_eq!(Codec.args.len(), Command.args.len());

		assert_eq!(
			Codec,

			DescriptorCodec::For(Command.wire).unwrap_or_else(|| {
				panic!(
					"central DescriptorCodec::For has no codec for {}",

					Command.wire
				)
			}),

			"wire {}",

			Command.wire
		);

		let Args = Args_For(Command);

		assert!(
			Validate_Fn(Command.wire, &Args).is_ok(),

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

		assert_eq!(
			Decode_Fn(Command.wire, &Args)
				.unwrap_or_else(|Error| {
					panic!(
						"decode rejected valid args for {}: {Error}",

						Command.wire
					)
				})
				.unwrap_or_else(|| panic!("{} must decode", Command.wire))
				.wire(),

			Command.wire
		);

		for (Index, Spec) in Command.args.iter().enumerate() {
			let Some(Bad) = Invalid_Value(Spec.kind) else {
				continue;
			};

			// Decode-mode validation intentionally coerces a present
			// non-boolean optional flag to `false`, matching the manual
			// decoder, so a wrong-typed optional Bool is not an error here.
			if matches!(Spec.kind, ArgKind::Enum::Bool) && !Spec.required {
				continue;
			}

			let mut Bad_Args = Args.clone();

			Place(&mut Bad_Args, Spec, Bad.clone());

			let Error = Validate_Fn(Command.wire, &Bad_Args)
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

			let Some(Expected_Manual) =
				Remaining_Manual_Error(Command.wire, Spec)
					.or_else(|| Expected_Manual_Error(Spec, &Bad))

			else {
				// Optional bool coercion: strict validation rejects the
				// non-boolean, decode-compatible validation and the manual
				// decoder both accept it and coerce it to `false`.
				assert!(
					Codec.Validate_Args(&Bad_Args).is_err(),

					"strict codec accepted non-boolean {} for {}",

					Spec.name,

					Command.wire
				);

				assert!(
					Validate_Fn(Command.wire, &Bad_Args).is_ok(),

					"decode codec rejected coerced arg {} for {}",

					Spec.name,

					Command.wire
				);

				assert!(
					Decode_Fn(Command.wire, &Bad_Args)
						.expect("manual decode must coerce optional bool")
						.is_some(),

					"wire {} arg {}",

					Command.wire,

					Spec.name
				);

				continue;
			};

			// Decode remains authoritative for the error string; an Err result
			// carries no command.
			let Manual = Decode_Fn(Command.wire, &Bad_Args)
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

			let ArgSource::Enum::Positional(Position) = Spec.source else {
				continue;
			};

			let mut Missing = Args.clone();

			Missing.truncate(Position);

			let Error = Validate_Fn(Command.wire, &Missing)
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
				Decode_Fn(Command.wire, &Missing)
					.expect_err("manual decode must reject missing arg"),

				Remaining_Manual_Error(Command.wire, Spec)
					.unwrap_or_else(|| format!("Missing {}", Spec.name)),

				"wire {} missing {}",

				Command.wire,

				Spec.name
			);
		}
	}
}

#[test]
fn Central_Descriptor_Table_Covers_Every_Domain_Wire() {

	let Commands = All::Fn();

	assert!(
		Commands.len() >= 161,

		"domain descriptor table unexpectedly shrank: {}",

		Commands.len()
	);

	let Central = DescriptorCodec::All();

	#[cfg(feature = "ReactorCommands")]
	let Expected = Commands.len()

		+ crate::IPC::ReactorCommands::Descriptor::All::Fn().len();

	#[cfg(not(feature = "ReactorCommands"))]
	let Expected = Commands.len();

	assert_eq!(Central.len(), Expected);

	for Command in Commands {
		let Codec = Codec_For(Command.wire)
			.unwrap_or_else(|| panic!("no central codec for {}", Command.wire));

		assert_eq!(
			&Codec,

			Central
				.iter()
				.find(|Candidate| Candidate.wire == Command.wire)
				.unwrap_or_else(|| {
					panic!(
						"{} missing from DescriptorCodec::All()",

						Command.wire
					)
				}),

			"wire {}",

			Command.wire
		);

		assert_eq!(
			DescriptorCodec::For(Command.wire),

			Some(Codec),

			"wire {}",

			Command.wire
		);
	}

	assert_eq!(Codec_For("no:such:wire"), None);

	assert_eq!(DescriptorCodec::For("no:such:wire"), None);
}

#[test]
fn Structured_Codec_Error_For_Missing_Or_Invalid_Declared_Argument() {

	let Wire = "environment:get";

	let Missing =
		Validate_Fn(Wire, &[]).expect_err("missing key must fail codec");

	assert_eq!(Missing.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Missing.expected, "string");

	assert_eq!(Missing.actual, "missing");

	assert_eq!(
		Missing.message,

		"missing required argument \"environment key\""
	);

	assert_eq!(
		Missing.to_string(),

		"at args[0]: expected string, got missing: missing required argument \"environment key\""
	);

	// Manual decode rejects first with its own string; an Err result carries
	// no command.
	assert_eq!(
		Decode_Fn(Wire, &[]),

		Err("Missing environment key".to_string())
	);

	let Wrong = Validate_Fn(Wire, &[json!(42)])
		.expect_err("non-string key must fail codec");

	assert_eq!(Wrong.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Wrong.expected, "string");

	assert_eq!(Wrong.actual, "42");

	assert_eq!(
		Wrong.to_string(),

		"at args[0]: expected string, got 42: expected string"
	);

	assert_eq!(
		Decode_Fn(Wire, &[json!(42)]),

		Err("Argument environment key must be a string".to_string())
	);

	// A required JSON slot is declared and reported at its positional path.
	let Update = "configuration:update";

	let Missing_Value = Validate_Fn(Update, &[json!("editor.tabSize")])
		.expect_err("missing value must fail codec");

	assert_eq!(Missing_Value.path, vec!["args".to_string(), "[1]".to_string()]);

	assert_eq!(Missing_Value.expected, "any");

	assert_eq!(Missing_Value.actual, "missing");

	assert_eq!(
		Missing_Value.message,

		"missing required argument \"configuration value\""
	);

	assert_eq!(
		Decode_Fn(Update, &[json!("editor.tabSize")]),

		Err("Missing configuration value".to_string())
	);

	// A wrong-typed Number slot is reported with its declared path.
	let Show = "terminal:show";

	let Wrong_ID = Validate_Fn(Show, &[json!("not-a-number")])
		.expect_err("non-number terminal id must fail codec");

	assert_eq!(Wrong_ID.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Wrong_ID.expected, "number");

	assert_eq!(Wrong_ID.actual, "\"not-a-number\"");

	assert_eq!(
		Wrong_ID.to_string(),

		"at args[0]: expected number, got \"not-a-number\": expected number"
	);

	assert_eq!(
		Decode_Fn(Show, &[json!("not-a-number")]),

		Err("Argument terminal_id must be a number".to_string())
	);

	// A `Remaining::Decode` row reports the same structured codec error at its
	// declared slot while the handler's own error string stays authoritative.
	let Add = "keybinding:add";

	let Missing_Keybinding =
		Validate_Fn(Add, &[json!("workbench.action.files.save")])
			.expect_err("missing keybinding must fail codec");

	assert_eq!(
		Missing_Keybinding.path,

		vec!["args".to_string(), "[1]".to_string()]
	);

	assert_eq!(Missing_Keybinding.expected, "string");

	assert_eq!(Missing_Keybinding.actual, "missing");

	assert_eq!(
		Missing_Keybinding.message,

		"missing required argument \"keybinding\""
	);

	assert_eq!(
		Decode_Fn(Add, &[json!("workbench.action.files.save")]),

		Err("keybinding:add requires keybinding".to_string())
	);

	let Wrong_Theme = Validate_Fn("themes:set", &[json!(7)])
		.expect_err("non-string theme id must fail codec");

	assert_eq!(Wrong_Theme.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Wrong_Theme.expected, "string");

	assert_eq!(Wrong_Theme.actual, "7");

	assert_eq!(
		Decode_Fn("themes:set", &[json!(7)]),

		Err("themes:set requires themeID as first argument".to_string())
	);
}

#[test]
fn Decode_Accepts_Handler_Forms_With_Validation_Active() {

	use Store::Foundation::Vocabulary::IPC as Wire;

	// Extra trailing positional arguments are ignored by codec and decoder.
	assert_eq!(
		Accepts(
			Wire::Environment_Get,

			&[json!("PATH"), json!("extra"), json!(42)]
		),

		Command::Enum::EnvironmentGet { key:"PATH".to_string() }
	);

	assert_eq!(
		Accepts(Wire::Terminal_Hide, &[json!(7), json!("ignored")]),

		Command::Enum::TerminalHide { terminal_id:7 }
	);

	for WireName in
		[Wire::Storage_Keys, Wire::Process_Get_Arch, Wire::Themes_List]
	{
		Accepts(WireName, &[json!({"ignored":true}), json!(7)]);
	}

	// Optional slots absent from the wire keep the manual defaults.
	assert_eq!(
		Accepts(Wire::Notification_Show, &[]),

		Command::Enum::NotificationShow {
			message:String::new(),
			severity:"info".to_string(),
			actions:json!([]),
		}
	);

	assert_eq!(
		Accepts(Wire::Output_Create, &[]),

		Command::Enum::OutputCreate { channel:"Output".to_string() }
	);

	assert_eq!(
		Accepts(Wire::Output_Append_Line, &[]),

		Command::Enum::OutputAppendLine {
			channel:String::new(),
			text:String::new(),
		}
	);

	assert_eq!(
		Accepts(Wire::Output_Append_Line, &[json!("chan")]),

		Command::Enum::OutputAppendLine {
			channel:"chan".to_string(),
			text:String::new(),
		}
	);

	assert_eq!(
		Accepts(
			Wire::Output_Append_Line,

			&[json!("chan"), json!("text"), json!("extra")]
		),

		Command::Enum::OutputAppendLine {
			channel:"chan".to_string(),
			text:"text".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::Output_Replace, &[json!("chan"), json!("body")]),

		Command::Enum::OutputReplace {
			channel:"chan".to_string(),
			text:"body".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::Output_Show, &[]),

		Command::Enum::OutputShow { channel:String::new() }
	);

	assert_eq!(
		Accepts(Wire::Output_Clear, &[]),

		Command::Enum::OutputClear { channel:String::new() }
	);

	assert_eq!(
		Accepts(Wire::Output_Dispose, &[]),

		Command::Enum::OutputDispose { channel:String::new() }
	);

	assert_eq!(
		Accepts(Wire::Terminal_Show, &[]),

		Command::Enum::TerminalShow { terminal_id:0, preserve_focus:false }
	);

	assert_eq!(
		Accepts(Wire::Storage_Get_Items, &[]),

		Command::Enum::StorageGetItems { request:Value::Null }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Resize, &[]),

		Command::Enum::LocalPTYResize { arguments:Vec::new() }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Create_Process, &[]),

		Command::Enum::LocalPTYCreateProcess { arguments:Vec::new() }
	);

	assert_eq!(
		Accepts(Wire::Progress_Begin, &[]),

		Command::Enum::ProgressBegin {
			location:"notification".to_string(),
			title:String::new(),
			cancellable:false,
		}
	);

	// Optional JSON slots accept `null` and arbitrary values verbatim.
	assert_eq!(
		Accepts(Wire::Storage_Set, &[json!("k"), json!(null)]),

		Command::Enum::StorageSet { key:"k".to_string(), value:Value::Null }
	);

	assert_eq!(
		Accepts(
			Wire::Notification_Show,

			&[json!("msg"), json!("warn"), json!(null)]
		),

		Command::Enum::NotificationShow {
			message:"msg".to_string(),
			severity:"warn".to_string(),
			actions:json!([]),
		}
	);

	assert_eq!(
		Accepts(Wire::Debug_Add_Breakpoints, &[json!(null)]),

		Command::Enum::DebugAddBreakpoints { breakpoints:json!([]) }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Set_Terminal_Layout_Info, &[json!(null)]),

		Command::Enum::LocalPTYSetTerminalLayoutInfo { payload:Value::Null }
	);

	assert_eq!(
		Accepts(Wire::Search_Cancel, &[json!(null)]),

		Command::Enum::SearchCancel { search_id:Value::Null }
	);

	// Optional booleans coerce non-booleans (and null) to `false`.
	assert_eq!(
		Accepts(Wire::Terminal_Show, &[json!(5), json!("yes")]),

		Command::Enum::TerminalShow { terminal_id:5, preserve_focus:false }
	);

	assert_eq!(
		Accepts(Wire::Terminal_Show, &[json!(5), json!(null)]),

		Command::Enum::TerminalShow { terminal_id:5, preserve_focus:false }
	);

	assert_eq!(
		Accepts(Wire::Terminal_Show, &[json!(5), json!(true)]),

		Command::Enum::TerminalShow { terminal_id:5, preserve_focus:true }
	);

	assert_eq!(
		Accepts(
			Wire::Progress_Begin,

			&[json!("notification"), json!("title"), json!(7)]
		),

		Command::Enum::ProgressBegin {
			location:"notification".to_string(),
			title:"title".to_string(),
			cancellable:false,
		}
	);

	assert_eq!(
		Accepts(
			Wire::Notification_Show_Progress,

			&[json!("title"), json!("coerced")]
		),

		Command::Enum::NotificationShowProgress {
			title:"title".to_string(),
			cancellable:false,
		}
	);

	// Terminal positional forms: optional trailing text and ids.
	assert_eq!(
		Accepts(Wire::Terminal_Send_Text, &[json!(7)]),

		Command::Enum::TerminalSendText { terminal_id:7, text:String::new() }
	);

	assert_eq!(
		Accepts(Wire::Terminal_Send_Text, &[json!(7), json!("hi")]),

		Command::Enum::TerminalSendText {
			terminal_id:7,
			text:"hi".to_string(),
		}
	);

	assert_eq!(
		Accepts(
			Wire::Terminal_Send_Text,

			&[json!(7), json!("hi"), json!("extra")]
		),

		Command::Enum::TerminalSendText {
			terminal_id:7,
			text:"hi".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::Terminal_Dispose, &[json!(9)]),

		Command::Enum::TerminalDispose { terminal_id:9 }
	);

	assert_eq!(
		Accepts(Wire::Terminal_Dispose, &[json!(18446744073709551615u64)]),

		Command::Enum::TerminalDispose { terminal_id:u64::MAX }
	);

	// Absent or non-u64 optional ids keep the handler's own error strings.
	assert!(Validate_Fn(Wire::Terminal_Dispose, &[]).is_ok());

	assert_eq!(
		Decode_Fn(Wire::Terminal_Dispose, &[]),

		Err("terminal:dispose requires terminal_id as first argument"
			.to_string())
	);

	for ID in [json!(-1), json!(1.5)] {
		assert!(
			Validate_Fn(Wire::Terminal_Dispose, &[ID.clone()]).is_ok(),

			"number shape accepts {ID}"
		);

		assert_eq!(
			Decode_Fn(Wire::Terminal_Dispose, &[ID.clone()]),

			Err("terminal:dispose requires terminal_id as first argument"
				.to_string())
		);
	}

	assert_eq!(
		Decode_Fn(Wire::Terminal_Dispose, &[json!(null)]),

		Err("Argument terminal_id must be a number".to_string())
	);

	assert!(Validate_Fn(Wire::Terminal_Dispose, &[json!(null)]).is_err());

	// Object-vs-positional terminal resize and createProcess vectors are
	// carried verbatim; only their declared leading JSON slots are validated.
	let Resize_Object = vec![json!({"cols":80,"rows":24})];

	assert_eq!(
		Accepts(Wire::Local_PTY_Resize, &Resize_Object),

		Command::Enum::LocalPTYResize { arguments:Resize_Object.clone() }
	);

	let Resize_Positional = vec![json!(1), json!(2), json!(3), json!(4)];

	assert_eq!(
		Accepts(Wire::Local_PTY_Resize, &Resize_Positional),

		Command::Enum::LocalPTYResize { arguments:Resize_Positional.clone() }
	);

	let Mixed =
		vec![json!("terminal"), json!(true), json!(null), json!({"a":[1]})];

	assert_eq!(
		Accepts(Wire::Local_PTY_Resize, &Mixed),

		Command::Enum::LocalPTYResize { arguments:Mixed.clone() }
	);

	let Create = vec![json!({"command":"pwsh"}), json!("extra")];

	assert_eq!(
		Accepts(Wire::Local_PTY_Create_Process, &Create),

		Command::Enum::LocalPTYCreateProcess { arguments:Create.clone() }
	);

	// Search query rows accept the object query and the variable-length
	// positional pattern shape, forwarding every argument verbatim.
	let Object_Query = vec![json!({"pattern":"needle"})];

	assert_eq!(
		Accepts(Wire::Search_Text_Search, &Object_Query),

		Command::Enum::SearchTextSearch { arguments:Object_Query.clone() }
	);

	let Positional_Query = vec![
		json!("needle"),

		json!({"include":"*.rs"}),

		json!(true),

		json!(null),
	];

	assert_eq!(
		Accepts(Wire::Search_Text_Search, &Positional_Query),

		Command::Enum::SearchTextSearch { arguments:Positional_Query.clone() }
	);

	let Find_Files = vec![json!({"pattern":"*.rs"}), json!("extra"), json!(7)];

	assert_eq!(
		Accepts(Wire::Search_Find_Files, &Find_Files),

		Command::Enum::SearchFindFiles { arguments:Find_Files.clone() }
	);

	// workingCopy dirty flag is a JSON slot: non-booleans mean `true`, and a
	// missing URI keeps the handler's own error string.
	assert_eq!(
		Accepts(
			Wire::Working_Copy_Set_Dirty,

			&[json!("file:///a.ts"), json!("not-bool")]
		),

		Command::Enum::WorkingCopySetDirty {
			uri:"file:///a.ts".to_string(),
			dirty:true,
		}
	);

	assert_eq!(
		Accepts(
			Wire::Working_Copy_Set_Dirty,

			&[json!("file:///a.ts"), json!(false)]
		),

		Command::Enum::WorkingCopySetDirty {
			uri:"file:///a.ts".to_string(),
			dirty:false,
		}
	);

	assert!(Validate_Fn(Wire::Working_Copy_Set_Dirty, &[]).is_ok());

	assert_eq!(
		Decode_Fn(Wire::Working_Copy_Set_Dirty, &[]),

		Err("workingCopy:setDirty requires uri".to_string())
	);

	assert!(Validate_Fn(Wire::Working_Copy_Is_Dirty, &[]).is_ok());

	assert_eq!(
		Decode_Fn(Wire::Working_Copy_Is_Dirty, &[]),

		Err("workingCopy:isDirty requires uri".to_string())
	);

	// Number edges: the codec accepts every JSON number; the manual decoder
	// keeps its own u64/f64 normalization.
	assert_eq!(
		Accepts(Wire::SCM_Set_Active_Provider, &[json!(3)]),

		Command::Enum::SCMSetActiveProvider { handle:3 }
	);

	assert_eq!(
		Accepts(Wire::SCM_Set_Active_Provider, &[json!(-1)]),

		Command::Enum::SCMSetActiveProvider { handle:0 }
	);

	assert_eq!(
		Accepts(Wire::SCM_Set_Active_Provider, &[json!(1.5)]),

		Command::Enum::SCMSetActiveProvider { handle:0 }
	);

	assert_eq!(
		Accepts(Wire::SCM_Set_Active_Provider, &[]),

		Command::Enum::SCMSetActiveProvider { handle:0 }
	);

	assert_eq!(
		Accepts(
			Wire::Notification_Update_Progress,

			&[json!("id"), json!(2.5), json!("msg")]
		),

		Command::Enum::NotificationUpdateProgress {
			id:"id".to_string(),
			increment:2.5,
			message:"msg".to_string(),
		}
	);

	// Remaining::Decode rows: handler-lenient optional slots are JSON in the
	// descriptor, required leading slots are String, and extra arguments pass.
	assert_eq!(
		Accepts(
			Wire::Commands_Execute,

			&[json!("workbench.action.files.save"), json!("arg"), json!(7)]
		),

		Command::Enum::CommandsExecute {
			command_id:"workbench.action.files.save".to_string(),
			arguments:vec![json!("arg"), json!(7)],
		}
	);

	assert_eq!(
		Accepts(
			Wire::Keybinding_Add,

			&[json!("workbench.action.files.save"), json!("ctrl+k"), json!(42)]
		),

		Command::Enum::KeybindingAdd {
			command_id:"workbench.action.files.save".to_string(),
			keybinding:"ctrl+k".to_string(),
			when:None,
		}
	);

	assert_eq!(
		Accepts(
			Wire::Keybinding_Resolve,

			&[json!("ctrl+k"), json!("not-an-object")]
		),

		Command::Enum::KeybindingResolve {
			key_expression:"ctrl+k".to_string(),
			context:json!({}),
		}
	);

	assert_eq!(
		Accepts(Wire::Keybinding_Evaluate_When, &[]),

		Command::Enum::KeybindingEvaluateWhen { clause:None, context:None }
	);

	assert_eq!(
		Accepts(
			Wire::Decorations_Get_Many,

			&[json!(["file:///a", 42, null, "file:///b"])]
		),

		Command::Enum::DecorationsGetMany {
			uris:vec!["file:///a".to_string(), "file:///b".to_string()],
		}
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Refresh_Property, &[json!(-1), json!(1.5)]),

		Command::Enum::LocalPTYRefreshProperty { terminal_id:0, property_id:0 }
	);

	assert_eq!(
		Accepts(Wire::Themes_Set, &[json!("Default Dark+")]),

		Command::Enum::ThemesSet { theme_id:"Default Dark+".to_string() }
	);

	// Literal localPty atoms and debug:asDebugSourceUri: lenient ids, signals
	// and source/session payloads stay optional JSON slots, so every handler
	// form passes validation while the manual decode owns the defaults.
	assert_eq!(
		Accepts(Wire::Local_PTY_Get_CWD, &[json!(-1), json!("ignored")]),

		Command::Enum::LocalPTYGetCWD { terminal_id:0 }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Get_Initial_CWD, &[json!("7")]),

		Command::Enum::LocalPTYGetInitialCWD { terminal_id:0 }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Clear_Buffer, &[json!(1.5)]),

		Command::Enum::LocalPTYClearBuffer { terminal_id:0 }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Send_Signal, &[json!(7), json!(2)]),

		Command::Enum::LocalPTYSendSignal {
			terminal_id:7,
			signal:"2".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Send_Signal, &[json!(7), json!(-2)]),

		Command::Enum::LocalPTYSendSignal {
			terminal_id:7,
			signal:String::new(),
		}
	);

	for (WireName, Expected) in [
		(
			Wire::Local_PTY_Accept_Detach_Instance_Reply,

			Command::Enum::LocalPTYAcceptDetachInstanceReply,
		),

		(Wire::Local_PTY_Get_WSL_Path, Command::Enum::LocalPTYGetWslPath),

		(
			Wire::Local_PTY_Request_Detach_Instance,

			Command::Enum::LocalPTYRequestDetachInstance,
		),

		(
			Wire::Local_PTY_Set_Next_Command_ID,

			Command::Enum::LocalPTYSetNextCommandID,
		),

		(
			Wire::Local_PTY_Set_Parent_Window,

			Command::Enum::LocalPTYSetParentWindow,
		),

		(
			Wire::Local_PTY_Set_Unicode_Version,

			Command::Enum::LocalPTYSetUnicodeVersion,
		),

		(Wire::Local_PTY_Shutdown_All, Command::Enum::LocalPTYShutdownAll),
	] {
		assert_eq!(Accepts(WireName, &[]), Expected);

		assert_eq!(Accepts(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	assert_eq!(
		Accepts(
			Wire::Debug_As_Debug_Source_URI,

			&[json!({
				"source":{ "path":"/tmp/a.rs" },
				"sessionId":"s1",
			})]
		),

		Command::Enum::DebugAsDebugSourceURI {
			source:json!({ "path":"/tmp/a.rs" }),
			session_id:"s1".to_string(),
		}
	);

	// Wave-9 localPty relay rows and workspace lifecycle/recently-opened rows
	// declare only optional JSON slots, so every handler-lenient argument form
	// passes validation while the manual decode owns the defaults.
	assert_eq!(
		Accepts(Wire::Local_PTY_Start, &[json!("7"), json!("ignored")]),

		Command::Enum::LocalPTYStart { terminal_id:0 }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Free_Port_Kill_Process, &[json!(-1)]),

		Command::Enum::LocalPTYFreePortKillProcess { port:0 }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Revive_Terminal_Processes, &[json!("states")]),

		Command::Enum::LocalPTYReviveTerminalProcesses {
			arguments:vec![json!("states")],
		}
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Set_Active, &[json!("not-an-integer")]),

		Command::Enum::LocalPTYSetActive { terminal_id:None }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Set_CWD, &[json!(-1), json!(7)]),

		Command::Enum::LocalPTYSetCWD { terminal_id:-1, cwd:String::new() }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Set_Interacted, &[json!({ "id":7 })]),

		Command::Enum::LocalPTYSetInteracted { payload:json!({ "id":7 }) }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Set_Shell_Integration_Active, &[]),

		Command::Enum::LocalPTYSetShellIntegrationActive { terminal_id:0 }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Shell_Execution_Start, &[json!([1, 2])]),

		Command::Enum::LocalPTYShellExecutionStart { payload:json!([1, 2]) }
	);

	assert_eq!(
		Accepts(Wire::Local_PTY_Shell_Execution_End, &[json!(null)]),

		Command::Enum::LocalPTYShellExecutionEnd { payload:Value::Null }
	);

	assert_eq!(
		Accepts(
			Wire::Local_PTY_Update_Property,

			&[json!(7), json!(2), json!("build")]
		),

		Command::Enum::LocalPTYUpdateProperty {
			terminal_id:7,
			property_id:2,
			value:"build".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::Workspaces_Enter_Workspace, &[json!("file:///tmp/a")]),

		Command::Enum::WorkspacesEnterWorkspace {
			target:json!("file:///tmp/a")
		}
	);

	assert_eq!(
		Accepts(
			Wire::Workspaces_Create_Untitled_Workspace,

			&[json!("ignored")]
		),

		Command::Enum::WorkspacesCreateUntitledWorkspace
	);

	assert_eq!(
		Accepts(
			Wire::Workspaces_Delete_Untitled_Workspace,

			&[json!({ "configPath":"/tmp/a" })]
		),

		Command::Enum::WorkspacesDeleteUntitledWorkspace {
			target:json!({ "configPath":"/tmp/a" }),
		}
	);

	assert_eq!(
		Accepts(
			Wire::Workspaces_Add_Recently_Opened,

			&[json!([{ "folderUri":"file:///tmp/a" }])]
		),

		Command::Enum::WorkspacesAddRecentlyOpened {
			entries:vec![json!({ "folderUri":"file:///tmp/a" })],
		}
	);

	assert_eq!(
		Accepts(Wire::Workspaces_Remove_Recently_Opened, &[json!(7)]),

		Command::Enum::WorkspacesRemoveRecentlyOpened { uri:String::new() }
	);

	assert_eq!(
		Accepts(Wire::Workspaces_Clear_Recently_Opened, &[json!("ignored")]),

		Command::Enum::WorkspacesClearRecentlyOpened
	);
}

#[test]
fn All_Domain_Arguments_Are_Shape_Compatible_Positional_Slots() {

	let mut Total = 0usize;

	for Command in All::Fn() {
		for Spec in Command.args {
			Total += 1;

			assert!(
				matches!(Spec.source, ArgSource::Enum::Positional(_)),

				"wire {} arg {} is not positional",

				Command.wire,

				Spec.name
			);

			assert!(
				matches!(
					Spec.kind,

					ArgKind::Enum::JSON
						| ArgKind::Enum::String
						| ArgKind::Enum::Number
						| ArgKind::Enum::Bool
				),

				"wire {} arg {} declares Path or Content",

				Command.wire,

				Spec.name
			);
		}
	}

	assert!(Total >= 157, "domain argument count shrank: {Total}");
}

#[test]
fn Adapter_Is_A_Noop_For_Wires_Without_Codecs() {

	for WireName in [
		"",

		"no:such:wire",

		"configuration:notACommand",

		"terminal:notACommand",

		"keybinding:notACommand",

		"file:notACommand",
	] {
		assert!(Codec_For(WireName).is_none(), "wire {WireName}");

		assert!(
			Validate_Fn(WireName, &[json!(42)]).is_ok(),

			"adapter must not validate unknown wire {WireName}"
		);

		assert_eq!(
			Decode_Fn(WireName, &[json!(42)]),

			Ok::<Option<Command::Enum>, String>(None)
		);
	}

	// The `file:*` wires have ReactorCodecs table codecs but are not domain
	// rows: domain decode still returns `Ok(None)` before validation runs.
	#[cfg(feature = "ReactorCommands")]
	assert!(DescriptorCodec::For("file:readFile").is_some());

	// Every domain wire is now covered by the central table itself.
	assert!(DescriptorCodec::For("environment:get").is_some());

	assert!(DescriptorCodec::For("terminal:show").is_some());

	assert_eq!(
		Decode_Fn("file:readFile", &[json!(42)]),

		Ok::<Option<Command::Enum>, String>(None)
	);
}

#[test]
fn Codec_Accepted_Is_A_Superset_Of_Manual_Decode_For_Every_Domain_Wire() {

	let Commands = All::Fn();

	assert!(
		Commands.len() >= 161,

		"domain descriptor table unexpectedly shrank: {}",

		Commands.len()
	);

	let mut Checked:usize = 0;

	let mut Manual_Accepted:usize = 0;

	for Command in Commands {
		for Args in Candidate_Args(Command) {
			Checked += 1;

			let Manual = Decode_Fn(Command.wire, &Args);

			let Codec = Validate_Fn(Command.wire, &Args);

			if Manual.is_ok() {
				Manual_Accepted += 1;

				assert!(
					Codec.is_ok(),

					"codec rejected args the manual decoder accepted for {}: {Args:?} -> {:?}",

					Command.wire,

					Codec.as_ref().err()
				);
			}

			if let Err(Error) = &Codec {
				// Contrapositive of the superset property: anything the codec
				// rejects is also rejected by the manual decoder, so no valid
				// command is lost.
				assert!(
					Manual.is_err(),

					"codec rejected args for {} that manual decode accepted: {Args:?}: {Error}",

					Command.wire
				);
			}
		}
	}

	assert!(Checked > 120);

	assert!(Manual_Accepted > 0);
}

#[cfg(feature = "ReactorCommands")]
#[test]
fn Shape_Mapping_Matches_ReactorCodecs_ArgShape() {

	use crate::IPC::{
		ReactorCodecs::{Shape_For_ArgKind, Shape_For_Domain_ArgKind},
		ReactorCommands::Descriptor::ArgKind as File_ArgKind,
	};

	for (Domain, File) in [
		(ArgKind::Enum::Path, File_ArgKind::Enum::Path),

		(ArgKind::Enum::String, File_ArgKind::Enum::String),

		(ArgKind::Enum::JSON, File_ArgKind::Enum::JSON),

		(ArgKind::Enum::Bool, File_ArgKind::Enum::Bool),

		(ArgKind::Enum::Number, File_ArgKind::Enum::Number),

		(ArgKind::Enum::Content, File_ArgKind::Enum::Content),
	] {
		assert_eq!(
			Shape_For_Domain_ArgKind(Domain),

			Shape_For_ArgKind(File),

			"kind {Domain:?}"
		);
	}
}

#[test]
fn Domain_Shape_Mapping_Is_Exposed_By_The_Central_Table() {

	use Reactor::Codec::Shape;

	use crate::IPC::ReactorCodecs::Shape_For_Domain_ArgKind;

	assert_eq!(Shape_For_Domain_ArgKind(ArgKind::Enum::String), Shape::String);

	assert_eq!(Shape_For_Domain_ArgKind(ArgKind::Enum::JSON), Shape::Any);

	assert_eq!(Shape_For_Domain_ArgKind(ArgKind::Enum::Bool), Shape::Boolean);

	assert_eq!(Shape_For_Domain_ArgKind(ArgKind::Enum::Number), Shape::Number);

	// No live domain row declares `Path` or `Content`; the central mapping
	// still covers both kinds for future rows.
	assert!(
		Shape_For_Domain_ArgKind(ArgKind::Enum::Path)
			.Validate(&json!({"fsPath":"/tmp/a"}))
			.is_ok()
	);

	assert!(
		Shape_For_Domain_ArgKind(ArgKind::Enum::Path)
			.Validate(&json!(42))
			.is_err()
	);

	assert!(
		Shape_For_Domain_ArgKind(ArgKind::Enum::Content)
			.Validate(&json!({"buffer":[104, 105]}))
			.is_ok()
	);

	assert!(
		Shape_For_Domain_ArgKind(ArgKind::Enum::Content)
			.Validate(&json!(true))
			.is_err()
	);
}
