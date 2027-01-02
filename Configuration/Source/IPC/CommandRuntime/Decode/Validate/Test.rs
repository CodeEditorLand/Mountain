//! # LibraryMountain::IPC::CommandRuntime::Decode::Validate::Test: codec validation for domain decode
//!
//! ## Contract
//!
//! - Compiled only with `ReactorCodecs` and `ReactorDomainCommands` (the
//!   adapter module exists only under `ReactorCodecs`).
//! - `Validate::Fn` validates every compiled domain wire (the 99
//!   descriptor-match rows plus the 56 `Decode::Remaining` rows) through the
//!   central `ReactorCodecs::DescriptorCodec` table: `Codec_For(wire)` is
//!   exactly `DescriptorCodec::For(wire)`, which derives every domain row from
//!   `CommandDescriptor::All::Domain::Fn()` with no local fallback. Valid
//!   arguments pass, and a wrong-typed or missing declared argument returns a
//!   structured `CodecError` whose path is the declared `ArgSource` path and
//!   whose `expected` is the codec arg's `Shape::Describe()`.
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
	CommandDescriptor::{
		All::Domain as All,
		ArgKind,
		ArgSource,
		ArgSpec,
		CommandDescriptor,
	},
	CommandRuntime::Command,
	ReactorCodecs::DescriptorCodec,
	WindServiceHandlers::Shared::Utilities::{
		Path::PathExtraction::Fn::Fn as ExtractPath,
		Wire::BufferBytes::Fn as BufferBytes,
	},
};
use super::{super::Fn::Fn as Decode_Fn, Codec_For, Fn as Validate_Fn};

/// A valid JSON value for one declared argument kind.
fn Valid_Value(Kind: ArgKind::ArgumentKind) -> Value {
	match Kind {
		ArgKind::ArgumentKind::Path => {
			json!("/tmp/land domain codec validation/plain.txt")
		},

		ArgKind::ArgumentKind::String => json!("land-codec-validation"),

		ArgKind::ArgumentKind::JSON => json!({"any":[1, "two", null]}),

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
fn Expected_Manual_Error(
	Spec: &ArgSpec::ArgumentSpec,

	Bad: &Value,
) -> Option<String> {
	match Spec.kind {
		ArgKind::ArgumentKind::Path => Some(ExtractPath(Bad).unwrap_err()),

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

/// The handler error string `Decode::Remaining` returns for a required leading
/// `String` slot, or `None` for a row decoded by the descriptor-driven match.
fn Remaining_Manual_Error(
	Wire: &str,

	Spec: &ArgSpec::ArgumentSpec,
) -> Option<String> {
	let ArgSource::ArgumentSource::Positional(Position) = Spec.source else {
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
fn Accepts(Wire: &str, Args: &[Value]) -> Command::Domain::Enum {
	assert!(
		Validate_Fn(Wire, Args).is_ok(),
		"codec rejected handler form for {Wire}: {Args:?}"
	);

	Decode_Fn::<Slice::Domain>(Wire, Args)
		.unwrap_or_else(|Error| {
			panic!("decode rejected handler form for {Wire}: {Error}")
		})
		.unwrap_or_else(|| panic!("{Wire} must decode"))
}

/// Representative candidate argument vectors for one descriptor row.
fn Candidate_Args(
	Command: &'static CommandDescriptor::CommandDescriptor,
) -> Vec<Vec<Value>> {
	let Valid = Args_For(Command);

	let mut Candidates: Vec<Vec<Value>> = Vec::new();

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
		Commands.len() >= 158,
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
			Decode_Fn::<Slice::Domain>(Command.wire, &Args)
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
			if matches!(Spec.kind, ArgKind::ArgumentKind::Bool)
				&& !Spec.required
			{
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
					Decode_Fn::<Slice::Domain>(Command.wire, &Bad_Args)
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
			let Manual = Decode_Fn::<Slice::Domain>(Command.wire, &Bad_Args)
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
				Decode_Fn::<Slice::Domain>(Command.wire, &Missing)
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
		Commands.len() >= 158,
		"domain descriptor table unexpectedly shrank: {}",
		Commands.len()
	);

	let Central = DescriptorCodec::All();

	#[cfg(feature = "ReactorCommands")]
	let Expected =
		Commands.len() + crate::IPC::CommandDescriptor::All::File::Fn().len();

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
		Decode_Fn::<Slice::Domain>(Wire, &[]),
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
		Decode_Fn::<Slice::Domain>(Wire, &[json!(42)]),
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
		Decode_Fn::<Slice::Domain>(Update, &[json!("editor.tabSize")]),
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
		Decode_Fn::<Slice::Domain>(Show, &[json!("not-a-number")]),
		Err("Argument terminal_id must be a number".to_string())
	);

	// A `Decode::Remaining` row reports the same structured codec error at its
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
		Decode_Fn::<Slice::Domain>(
			Add,
			&[json!("workbench.action.files.save")]
		),
		Err("keybinding:add requires keybinding".to_string())
	);

	let Wrong_Theme = Validate_Fn("themes:set", &[json!(7)])
		.expect_err("non-string theme id must fail codec");

	assert_eq!(Wrong_Theme.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Wrong_Theme.expected, "string");

	assert_eq!(Wrong_Theme.actual, "7");

	assert_eq!(
		Decode_Fn::<Slice::Domain>("themes:set", &[json!(7)]),
		Err("themes:set requires themeID as first argument".to_string())
	);
}

#[test]
fn Decode_Accepts_Handler_Forms_With_Validation_Active() {
	use Store::Foundation::Vocabulary::IPC as Wire;

	// Extra trailing positional arguments are ignored by codec and decoder.
	assert_eq!(
		Accepts(
			Wire::IPC::Environment::Get::Const,
			&[json!("PATH"), json!("extra"), json!(42)]
		),
		Command::Domain::EnvironmentGet { key: "PATH".to_string() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Terminal::Hide::Const, &[json!(7), json!("ignored")]),
		Command::Domain::TerminalHide { terminal_id: 7 }
	);

	for WireName in
		[Wire::IPC::Storage::Keys::Const, Wire::IPC::Process::Get_Arch::Const, Wire::IPC::Themes::List::Const]
	{
		Accepts(WireName, &[json!({"ignored":true}), json!(7)]);
	}

	// Optional slots absent from the wire keep the manual defaults.
	assert_eq!(
		Accepts(Wire::IPC::Notification::Show::Const, &[]),
		Command::Domain::NotificationShow {
			message: String::new(),
			severity: "info".to_string(),
			actions: json!([]),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Output::Create::Const, &[]),
		Command::Domain::OutputCreate { channel: "Output".to_string() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Output::Append_Line::Const, &[]),
		Command::Domain::OutputAppendLine {
			channel: String::new(),
			text: String::new(),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Output::Append_Line::Const, &[json!("chan")]),
		Command::Domain::OutputAppendLine {
			channel: "chan".to_string(),
			text: String::new(),
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Output::Append_Line::Const,
			&[json!("chan"), json!("text"), json!("extra")]
		),
		Command::Domain::OutputAppendLine {
			channel: "chan".to_string(),
			text: "text".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Output::Replace::Const, &[json!("chan"), json!("body")]),
		Command::Domain::OutputReplace {
			channel: "chan".to_string(),
			text: "body".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Output::Show::Const, &[]),
		Command::Domain::OutputShow { channel: String::new() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Output::Clear::Const, &[]),
		Command::Domain::OutputClear { channel: String::new() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Output::Dispose::Const, &[]),
		Command::Domain::OutputDispose { channel: String::new() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Terminal::Show::Const, &[]),
		Command::Domain::TerminalShow { terminal_id: 0, preserve_focus: false }
	);

	assert_eq!(
		Accepts(Wire::IPC::Storage::Get_Items::Const, &[]),
		Command::Domain::StorageGetItems { request: Value::Null }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Resize::Const, &[]),
		Command::Domain::LocalPTYResize { arguments: Vec::new() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Create_Process::Const, &[]),
		Command::Domain::LocalPTYCreateProcess { arguments: Vec::new() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Progress::Begin::Const, &[]),
		Command::Domain::ProgressBegin {
			location: "notification".to_string(),
			title: String::new(),
			cancellable: false,
		}
	);

	// Optional JSON slots accept `null` and arbitrary values verbatim.
	assert_eq!(
		Accepts(Wire::IPC::Storage::Set::Const, &[json!("k"), json!(null)]),
		Command::Domain::StorageSet {
			key: "k".to_string(),
			value: Value::Null
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Notification::Show::Const,
			&[json!("msg"), json!("warn"), json!(null)]
		),
		Command::Domain::NotificationShow {
			message: "msg".to_string(),
			severity: "warn".to_string(),
			actions: json!([]),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Debug::Add_Breakpoints::Const, &[json!(null)]),
		Command::Domain::DebugAddBreakpoints { breakpoints: json!([]) }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Set_Terminal_Layout_Info::Const, &[json!(null)]),
		Command::Domain::LocalPTYSetTerminalLayoutInfo { payload: Value::Null }
	);

	assert_eq!(
		Accepts(Wire::IPC::Search::Cancel::Const, &[json!(null)]),
		Command::Domain::SearchCancel { search_id: Value::Null }
	);

	// Optional booleans coerce non-booleans (and null) to `false`.
	assert_eq!(
		Accepts(Wire::IPC::Terminal::Show::Const, &[json!(5), json!("yes")]),
		Command::Domain::TerminalShow { terminal_id: 5, preserve_focus: false }
	);

	assert_eq!(
		Accepts(Wire::IPC::Terminal::Show::Const, &[json!(5), json!(null)]),
		Command::Domain::TerminalShow { terminal_id: 5, preserve_focus: false }
	);

	assert_eq!(
		Accepts(Wire::IPC::Terminal::Show::Const, &[json!(5), json!(true)]),
		Command::Domain::TerminalShow { terminal_id: 5, preserve_focus: true }
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Progress::Begin::Const,
			&[json!("notification"), json!("title"), json!(7)]
		),
		Command::Domain::ProgressBegin {
			location: "notification".to_string(),
			title: "title".to_string(),
			cancellable: false,
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Notification::Show_Progress::Const,
			&[json!("title"), json!("coerced")]
		),
		Command::Domain::NotificationShowProgress {
			title: "title".to_string(),
			cancellable: false,
		}
	);

	// Terminal positional forms: optional trailing text and ids.
	assert_eq!(
		Accepts(Wire::IPC::Terminal::Send_Text::Const, &[json!(7)]),
		Command::Domain::TerminalSendText {
			terminal_id: 7,
			text: String::new()
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Terminal::Send_Text::Const, &[json!(7), json!("hi")]),
		Command::Domain::TerminalSendText {
			terminal_id: 7,
			text: "hi".to_string(),
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Terminal::Send_Text::Const,
			&[json!(7), json!("hi"), json!("extra")]
		),
		Command::Domain::TerminalSendText {
			terminal_id: 7,
			text: "hi".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Terminal::Dispose::Const, &[json!(9)]),
		Command::Domain::TerminalDispose { terminal_id: 9 }
	);

	assert_eq!(
		Accepts(Wire::IPC::Terminal::Dispose::Const, &[json!(18446744073709551615u64)]),
		Command::Domain::TerminalDispose { terminal_id: u64::MAX }
	);

	// Absent or non-u64 optional ids keep the handler's own error strings.
	assert!(Validate_Fn(Wire::IPC::Terminal::Dispose::Const, &[]).is_ok());

	assert_eq!(
		Decode_Fn::<Slice::Domain>(Wire::IPC::Terminal::Dispose::Const, &[]),
		Err("terminal:dispose requires terminal_id as first argument"
			.to_string())
	);

	for ID in [json!(-1), json!(1.5)] {
		assert!(
			Validate_Fn(Wire::IPC::Terminal::Dispose::Const, &[ID.clone()]).is_ok(),
			"number shape accepts {ID}"
		);

		assert_eq!(
			Decode_Fn::<Slice::Domain>(Wire::IPC::Terminal::Dispose::Const, &[ID.clone()]),
			Err("terminal:dispose requires terminal_id as first argument"
				.to_string())
		);
	}

	assert_eq!(
		Decode_Fn::<Slice::Domain>(Wire::IPC::Terminal::Dispose::Const, &[json!(null)]),
		Err("Argument terminal_id must be a number".to_string())
	);

	assert!(Validate_Fn(Wire::IPC::Terminal::Dispose::Const, &[json!(null)]).is_err());

	// Object-vs-positional terminal resize and createProcess vectors are
	// carried verbatim; only their declared leading JSON slots are validated.
	let Resize_Object = vec![json!({"cols":80,"rows":24})];

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Resize::Const, &Resize_Object),
		Command::Domain::LocalPTYResize { arguments: Resize_Object.clone() }
	);

	let Resize_Positional = vec![json!(1), json!(2), json!(3), json!(4)];

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Resize::Const, &Resize_Positional),
		Command::Domain::LocalPTYResize {
			arguments: Resize_Positional.clone()
		}
	);

	let Mixed =
		vec![json!("terminal"), json!(true), json!(null), json!({"a":[1]})];

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Resize::Const, &Mixed),
		Command::Domain::LocalPTYResize { arguments: Mixed.clone() }
	);

	let Create = vec![json!({"command":"pwsh"}), json!("extra")];

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Create_Process::Const, &Create),
		Command::Domain::LocalPTYCreateProcess { arguments: Create.clone() }
	);

	// Search query rows accept the object query and the variable-length
	// positional pattern shape, forwarding every argument verbatim.
	let Object_Query = vec![json!({"pattern":"needle"})];

	assert_eq!(
		Accepts(Wire::IPC::Search::Text_Search::Const, &Object_Query),
		Command::Domain::SearchTextSearch { arguments: Object_Query.clone() }
	);

	let Positional_Query = vec![
		json!("needle"),
		json!({"include":"*.rs"}),
		json!(true),
		json!(null),
	];

	assert_eq!(
		Accepts(Wire::IPC::Search::Text_Search::Const, &Positional_Query),
		Command::Domain::SearchTextSearch {
			arguments: Positional_Query.clone()
		}
	);

	let Find_Files = vec![json!({"pattern":"*.rs"}), json!("extra"), json!(7)];

	assert_eq!(
		Accepts(Wire::IPC::Search::Find_Files::Const, &Find_Files),
		Command::Domain::SearchFindFiles { arguments: Find_Files.clone() }
	);

	// workingCopy dirty flag is a JSON slot: non-booleans mean `true`, and a
	// missing URI keeps the handler's own error string.
	assert_eq!(
		Accepts(
			Wire::IPC::Working_Copy::Set_Dirty::Const,
			&[json!("file:///a.ts"), json!("not-bool")]
		),
		Command::Domain::WorkingCopySetDirty {
			uri: "file:///a.ts".to_string(),
			dirty: true,
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Working_Copy::Set_Dirty::Const,
			&[json!("file:///a.ts"), json!(false)]
		),
		Command::Domain::WorkingCopySetDirty {
			uri: "file:///a.ts".to_string(),
			dirty: false,
		}
	);

	assert!(Validate_Fn(Wire::IPC::Working_Copy::Set_Dirty::Const, &[]).is_ok());

	assert_eq!(
		Decode_Fn::<Slice::Domain>(Wire::IPC::Working_Copy::Set_Dirty::Const, &[]),
		Err("workingCopy:setDirty requires uri".to_string())
	);

	assert!(Validate_Fn(Wire::IPC::Working_Copy::Is_Dirty::Const, &[]).is_ok());

	assert_eq!(
		Decode_Fn::<Slice::Domain>(Wire::IPC::Working_Copy::Is_Dirty::Const, &[]),
		Err("workingCopy:isDirty requires uri".to_string())
	);

	// Number edges: the codec accepts every JSON number; the manual decoder
	// keeps its own u64/f64 normalization.
	assert_eq!(
		Accepts(Wire::IPC::SCM::Set_Active_Provider::Const, &[json!(3)]),
		Command::Domain::SCMSetActiveProvider { handle: 3 }
	);

	assert_eq!(
		Accepts(Wire::IPC::SCM::Set_Active_Provider::Const, &[json!(-1)]),
		Command::Domain::SCMSetActiveProvider { handle: 0 }
	);

	assert_eq!(
		Accepts(Wire::IPC::SCM::Set_Active_Provider::Const, &[json!(1.5)]),
		Command::Domain::SCMSetActiveProvider { handle: 0 }
	);

	assert_eq!(
		Accepts(Wire::IPC::SCM::Set_Active_Provider::Const, &[]),
		Command::Domain::SCMSetActiveProvider { handle: 0 }
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Notification::Update_Progress::Const,
			&[json!("id"), json!(2.5), json!("msg")]
		),
		Command::Domain::NotificationUpdateProgress {
			id: "id".to_string(),
			increment: 2.5,
			message: "msg".to_string(),
		}
	);

	// Decode::Remaining rows: handler-lenient optional slots are JSON in the
	// descriptor, required leading slots are String, and extra arguments pass.
	assert_eq!(
		Accepts(
			Wire::IPC::Commands::Execute::Const,
			&[json!("workbench.action.files.save"), json!("arg"), json!(7)]
		),
		Command::Domain::CommandsExecute {
			command_id: "workbench.action.files.save".to_string(),
			arguments: vec![json!("arg"), json!(7)],
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Keybinding::Add::Const,
			&[json!("workbench.action.files.save"), json!("ctrl+k"), json!(42)]
		),
		Command::Domain::KeybindingAdd {
			command_id: "workbench.action.files.save".to_string(),
			keybinding: "ctrl+k".to_string(),
			when: None,
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Keybinding::Resolve::Const,
			&[json!("ctrl+k"), json!("not-an-object")]
		),
		Command::Domain::KeybindingResolve {
			key_expression: "ctrl+k".to_string(),
			context: json!({}),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Keybinding::Evaluate_When::Const, &[]),
		Command::Domain::KeybindingEvaluateWhen { clause: None, context: None }
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Decorations::Get_Many::Const,
			&[json!(["file:///a", 42, null, "file:///b"])]
		),
		Command::Domain::DecorationsGetMany {
			uris: vec!["file:///a".to_string(), "file:///b".to_string()],
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Refresh_Property::Const, &[json!(-1), json!(1.5)]),
		Command::Domain::LocalPTYRefreshProperty {
			terminal_id: 0,
			property_id: 0
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Themes::Set::Const, &[json!("Default Dark+")]),
		Command::Domain::ThemesSet { theme_id: "Default Dark+".to_string() }
	);

	// Literal localPty atoms and debug:asDebugSourceUri: lenient ids, signals
	// and source/session payloads stay optional JSON slots, so every handler
	// form passes validation while the manual decode owns the defaults.
	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Get_CWD::Const, &[json!(-1), json!("ignored")]),
		Command::Domain::LocalPTYGetCWD { terminal_id: 0 }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Get_Initial_CWD::Const, &[json!("7")]),
		Command::Domain::LocalPTYGetInitialCWD { terminal_id: 0 }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Clear_Buffer::Const, &[json!(1.5)]),
		Command::Domain::LocalPTYClearBuffer { terminal_id: 0 }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Send_Signal::Const, &[json!(7), json!(2)]),
		Command::Domain::LocalPTYSendSignal {
			terminal_id: 7,
			signal: "2".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Send_Signal::Const, &[json!(7), json!(-2)]),
		Command::Domain::LocalPTYSendSignal {
			terminal_id: 7,
			signal: String::new(),
		}
	);

	for (WireName, Expected) in [
		(
			Wire::IPC::Local_PTY::Accept_Detach_Instance_Reply::Const,
			Command::Domain::LocalPTYAcceptDetachInstanceReply,
		),
		(Wire::IPC::Local_PTY::Get_WSL_Path::Const, Command::Domain::LocalPTYGetWslPath),
		(
			Wire::IPC::Local_PTY::Request_Detach_Instance::Const,
			Command::Domain::LocalPTYRequestDetachInstance,
		),
		(
			Wire::IPC::Local_PTY::Set_Next_Command_ID::Const,
			Command::Domain::LocalPTYSetNextCommandID,
		),
		(
			Wire::IPC::Local_PTY::Set_Parent_Window::Const,
			Command::Domain::LocalPTYSetParentWindow,
		),
		(
			Wire::IPC::Local_PTY::Set_Unicode_Version::Const,
			Command::Domain::LocalPTYSetUnicodeVersion,
		),
		(Wire::IPC::Local_PTY::Shutdown_All::Const, Command::Domain::LocalPTYShutdownAll),
	] {
		assert_eq!(Accepts(WireName, &[]), Expected);

		assert_eq!(Accepts(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	assert_eq!(
		Accepts(
			Wire::IPC::Debug::As_Debug_Source_URI::Const,
			&[json!({
				"source":{ "path":"/tmp/a.rs" },
				"sessionId":"s1",
			})]
		),
		Command::Domain::DebugAsDebugSourceURI {
			source: json!({ "path":"/tmp/a.rs" }),
			session_id: "s1".to_string(),
		}
	);

	// Wave-9 localPty relay rows and workspace lifecycle/recently-opened rows
	// declare only optional JSON slots, so every handler-lenient argument form
	// passes validation while the manual decode owns the defaults.
	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Start::Const, &[json!("7"), json!("ignored")]),
		Command::Domain::LocalPTYStart { terminal_id: 0 }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Free_Port_Kill_Process::Const, &[json!(-1)]),
		Command::Domain::LocalPTYFreePortKillProcess { port: 0 }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const, &[json!("states")]),
		Command::Domain::LocalPTYReviveTerminalProcesses {
			arguments: vec![json!("states")],
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Set_Active::Const, &[json!("not-an-integer")]),
		Command::Domain::LocalPTYSetActive { terminal_id: None }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Set_CWD::Const, &[json!(-1), json!(7)]),
		Command::Domain::LocalPTYSetCWD { terminal_id: -1, cwd: String::new() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Set_Interacted::Const, &[json!({ "id":7 })]),
		Command::Domain::LocalPTYSetInteracted { payload: json!({ "id":7 }) }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Set_Shell_Integration_Active::Const, &[]),
		Command::Domain::LocalPTYSetShellIntegrationActive { terminal_id: 0 }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Shell_Execution_Start::Const, &[json!([1, 2])]),
		Command::Domain::LocalPTYShellExecutionStart { payload: json!([1, 2]) }
	);

	assert_eq!(
		Accepts(Wire::IPC::Local_PTY::Shell_Execution_End::Const, &[json!(null)]),
		Command::Domain::LocalPTYShellExecutionEnd { payload: Value::Null }
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Local_PTY::Update_Property::Const,
			&[json!(7), json!(2), json!("build")]
		),
		Command::Domain::LocalPTYUpdateProperty {
			terminal_id: 7,
			property_id: 2,
			value: "build".to_string(),
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Workspaces::Enter_Workspace::Const, &[json!("file:///tmp/a")]),
		Command::Domain::WorkspacesEnterWorkspace {
			target: json!("file:///tmp/a")
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Workspaces::Create_Untitled_Workspace::Const,
			&[json!("ignored")]
		),
		Command::Domain::WorkspacesCreateUntitledWorkspace
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Workspaces::Delete_Untitled_Workspace::Const,
			&[json!({ "configPath":"/tmp/a" })]
		),
		Command::Domain::WorkspacesDeleteUntitledWorkspace {
			target: json!({ "configPath":"/tmp/a" }),
		}
	);

	assert_eq!(
		Accepts(
			Wire::IPC::Workspaces::Add_Recently_Opened::Const,
			&[json!([{ "folderUri":"file:///tmp/a" }])]
		),
		Command::Domain::WorkspacesAddRecentlyOpened {
			entries: vec![json!({ "folderUri":"file:///tmp/a" })],
		}
	);

	assert_eq!(
		Accepts(Wire::IPC::Workspaces::Remove_Recently_Opened::Const, &[json!(7)]),
		Command::Domain::WorkspacesRemoveRecentlyOpened { uri: String::new() }
	);

	assert_eq!(
		Accepts(Wire::IPC::Workspaces::Clear_Recently_Opened::Const, &[json!("ignored")]),
		Command::Domain::WorkspacesClearRecentlyOpened
	);
}

#[test]
fn All_Domain_Arguments_Are_Shape_Compatible_Positional_Slots() {
	let mut Total = 0usize;

	for Command in All::Fn() {
		for Spec in Command.args {
			Total += 1;

			assert!(
				matches!(Spec.source, ArgSource::ArgumentSource::Positional(_)),
				"wire {} arg {} is not positional",
				Command.wire,
				Spec.name
			);

			assert!(
				matches!(
					Spec.kind,
					ArgKind::ArgumentKind::JSON
						| ArgKind::ArgumentKind::String
						| ArgKind::ArgumentKind::Number
						| ArgKind::ArgumentKind::Bool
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
			Decode_Fn::<Slice::Domain>(WireName, &[json!(42)]),
			Ok::<Option<Command::Domain::Enum>, String>(None)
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
		Decode_Fn::<Slice::Domain>("file:readFile", &[json!(42)]),
		Ok::<Option<Command::Domain::Enum>, String>(None)
	);
}

#[test]
fn Codec_Accepted_Is_A_Superset_Of_Manual_Decode_For_Every_Domain_Wire() {
	let Commands = All::Fn();

	assert!(
		Commands.len() >= 158,
		"domain descriptor table unexpectedly shrank: {}",
		Commands.len()
	);

	let mut Checked: usize = 0;

	let mut Manual_Accepted: usize = 0;

	for Command in Commands {
		for Args in Candidate_Args(Command) {
			Checked += 1;

			let Manual = Decode_Fn::<Slice::Domain>(Command.wire, &Args);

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
		CommandDescriptor::ArgKind as File_ArgKind,
		ReactorCodecs::{Shape_For_ArgKind, Shape_For_Domain_ArgKind},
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

#[test]
fn Domain_Shape_Mapping_Is_Exposed_By_The_Central_Table() {
	use Reactor::Codec::Shape;

	use crate::IPC::ReactorCodecs::Shape_For_Domain_ArgKind;

	assert_eq!(
		Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::String),
		Shape::String
	);

	assert_eq!(
		Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::JSON),
		Shape::Any
	);

	assert_eq!(
		Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Bool),
		Shape::Boolean
	);

	assert_eq!(
		Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Number),
		Shape::Number
	);

	// No live domain row declares `Path` or `Content`; the central mapping
	// still covers both kinds for future rows.
	assert!(
		Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Path)
			.Validate(&json!({"fsPath":"/tmp/a"}))
			.is_ok()
	);

	assert!(
		Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Path)
			.Validate(&json!(42))
			.is_err()
	);

	assert!(
		Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Content)
			.Validate(&json!({"buffer":[104, 105]}))
			.is_ok()
	);

	assert!(
		Shape_For_Domain_ArgKind(ArgKind::ArgumentKind::Content)
			.Validate(&json!(true))
			.is_err()
	);
}

use crate::IPC::CommandRuntime::Slice;