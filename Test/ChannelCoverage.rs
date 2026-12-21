//! # Mountain::Test::ChannelCoverage: Wind command table vs Mountain handlers
//!
//! ## Contract
//!
//! - `Every_Wind_Command_On_A_Served_Prefix_Has_A_Handler`: every
//!   `"prefix:method"` string literal in `Element/Wind/Source/IPC/Channel.ts`
//!   whose prefix is a registered `Registry::CHANNELS` prefix is handled by
//!   `DispatchMatch.rs`: the prefix has a `starts_with("prefix:")` arm, or the
//!   exact command is a `Store::Vocabulary::IPC` constant value referenced by
//!   an arm, or a literal `"prefix:method"` pattern exists.
//! - `MUST` check at least 280 Wind commands (guards against a vacuous pass).
//!
//! ## Limits
//!
//! - Text scan of `Channel.ts`, `DispatchMatch.rs` and `Vocabulary.rs`;
//!   comments count as references.
//! - Only commands whose prefix is registered in `Registry::CHANNELS` are
//!   checked; unserved-prefix commands are ignored here (the
//!   `Workbench_Requested_Channels_Are_Registered` gate covers channel
//!   registration).

use std::collections::BTreeSet;
use std::path::Path;

use Mountain::IPC::ChannelServer::Registry;

/// Extracts every `"prefix:method"` literal from `Text`.
fn Commands(Text:&str) -> Vec<String> {
	let mut Out = Vec::new();

	let Bytes = Text.as_bytes();

	let mut Index = 0;

	while Index < Bytes.len() {
		if Bytes[Index] != b'"' {
			Index += 1;

			continue;
		}

		let Start = Index + 1;

		let mut End = Start;

		while End < Bytes.len() && Bytes[End] != b'"' {
			End += 1;
		}

		if End >= Bytes.len() {
			break;
		}

		let Literal = &Text[Start..End];

		if let Some((Prefix, Method)) = Literal.split_once(':') {
			let Valid = |Part:&str| {
				!Part.is_empty()
					&& Part
						.bytes()
						.all(|Byte| Byte.is_ascii_alphanumeric() || Byte == b'_')
			};

			if Valid(Prefix) && Valid(Method) {
				Out.push(Literal.to_string());
			}
		}

		Index = End + 1;
	}

	Out
}

/// Every prefix with a `starts_with("prefix:")` guard in `Text`.
fn Starts_With_Prefixes(Text:&str) -> BTreeSet<String> {
	let mut Out = BTreeSet::new();

	let Marker = "starts_with(\"";

	let mut Index = 0;

	while let Some(Offset) = Text[Index..].find(Marker) {
		let Start = Index + Offset + Marker.len();

		if let Some(End) = Text[Start..].find('"') {
			let Literal = &Text[Start..Start + End];

			if let Some((Prefix, _)) = Literal.split_once(':') {
				Out.insert(Prefix.to_string());
			}

			Index = Start + End + 1;
		} else {
			break;
		}
	}

	Out
}

/// Parses `pub const Name:&str = "value";` rows from `Text` (allowing line
/// breaks between `=` and the string literal).
fn Vocabulary(Text:&str) -> Vec<(String, String)> {
	let mut Out = Vec::new();

	let Marker = "pub const ";

	let mut Index = 0;

	while let Some(Offset) = Text[Index..].find(Marker) {
		let Start = Index + Offset + Marker.len();

		let Some(Colon) = Text[Start..].find(':') else {
			break;
		};

		let Name = Text[Start..Start + Colon].trim().to_string();

		let Some(Eq) = Text[Start + Colon..].find('=') else {
			break;
		};

		let After_Eq = Start + Colon + Eq + 1;

		let Some(Quote_Offset) = Text[After_Eq..].find('"') else {
			break;
		};

		// Only whitespace may sit between `=` and the opening quote.
		let Between = &Text[After_Eq..After_Eq + Quote_Offset];

		if !Between.trim().is_empty() {
			Index = After_Eq;

			continue;
		}

		let Value_Start = After_Eq + Quote_Offset + 1;

		let Some(End) = Text[Value_Start..].find('"') else {
			break;
		};

		let Value_ = Text[Value_Start..Value_Start + End].to_string();

		Out.push((Name, Value_));

		Index = Value_Start + End + 1;
	}

	Out
}

#[test]
fn Every_Wind_Command_On_A_Served_Prefix_Has_A_Handler() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Land = Root.join("../..");

	let Wind = std::fs::read_to_string(
		Land.join("Element/Wind/Source/IPC/Channel.ts"),
	)
	.expect("Wind Channel.ts");

	let Dispatch = std::fs::read_to_string(
		Root.join("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs"),
	)
	.expect("DispatchMatch.rs");

	let Vocabulary_Text = std::fs::read_to_string(
		Land.join("Substrate/Store/Source/Vocabulary.rs"),
	)
	.expect("Vocabulary.rs");

	let Served: BTreeSet<&str> =
		Registry::CHANNELS.iter().map(|Row| Row.1).collect();

	let Prefixes = Starts_With_Prefixes(&Dispatch);

	let Values: std::collections::BTreeMap<String, String> =
		Vocabulary(&Vocabulary_Text).into_iter().collect();

	let mut Used_Constants = BTreeSet::new();

	let Const_Marker = "Store::Vocabulary::IPC::";

	let mut Index = 0;

	while let Some(Offset) = Dispatch[Index..].find(Const_Marker) {
		let Start = Index + Offset + Const_Marker.len();

		let End = Dispatch[Start..]
			.find(|Char:char| !(Char.is_ascii_alphanumeric() || Char == '_'))
			.map(|Offset| Start + Offset)
			.unwrap_or(Dispatch.len());

		Used_Constants.insert(Dispatch[Start..End].to_string());

		Index = End;
	}

	let Literals:BTreeSet<String> = Commands(&Dispatch).into_iter().collect();

	let Wind_Commands = Commands(&Wind);

	let mut Checked = 0usize;

	let mut Unhandled:Vec<String> = Vec::new();

	for Command in Wind_Commands {
		let Some((Prefix, _)) = Command.split_once(':') else {
			continue;
		};

		if !Served.contains(Prefix) {
			continue;
		}

		Checked += 1;

		let By_Prefix = Prefixes.contains(Prefix);

		let By_Literal = Literals.contains(&Command);

		let By_Constant = Used_Constants.iter().any(|Name| {
			Values
				.get(Name)
				.is_some_and(|Value_| Value_ == &Command)
		});

		if !(By_Prefix || By_Literal || By_Constant) {
			Unhandled.push(Command);
		}
	}

	assert!(
		Checked >= 280,
		"only {Checked} Wind commands matched served prefixes; expected >= 280"
	);

	assert!(
		Unhandled.is_empty(),
		"Wind commands on served prefixes without a Mountain handler: {:?}",
		Unhandled
	);
}
