//! # Mountain::Test::ChannelCoverage: Wind command table vs Mountain handlers
//!
//! ## Contract
//!
//! - `Every_Wind_Command_On_A_Served_Prefix_Has_A_Handler`: every
//!   `"prefix:method"` string literal in `Element/Wind/Source/IPC/Channel.ts`
//!   whose prefix is a registered `Registry::CHANNELS` prefix is handled
//!   method-exactly by Mountain's handler sources (`DispatchMatch.rs` plus
//!   every `.rs` under `IPC/WindServiceHandlers/`): the exact
//!   `"prefix:method"` literal appears, or the method is matched as a tuple
//!   `("prefix", "method")`, or the bare `"method"` literal appears (module
//!   `trim_start_matches` dispatch), or a referenced
//!   `Store::Vocabulary::IPC` constant equals the command. The event-only
//!   channel `profileStorageListener` (`onDidChange`) is allowed because its
//!   `DispatchMatch` arm returns an explicit typed `Method not found
//!   (event-only channel)`.
//! - `MUST` check at least 280 Wind commands (guards against a vacuous pass).
//!
//! ## Limits
//!
//! - Text scan of `Channel.ts`, `DispatchMatch.rs`, handler modules and
//!   `Vocabulary.rs`; comments count as references.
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
			if Bytes[End] == b'\\' {
				End += 2;

				continue;
			}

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
#[allow(dead_code)]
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

/// Concatenates every `.rs` file under `Dir` (recursive).
fn Handler_Sources(Dir:&Path) -> String {
	let mut Out = String::new();

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return Out;
	};

	for Entry in Entries.flatten() {
		let At = Entry.path();

		if At.is_dir() {
			Out.push_str(&Handler_Sources(&At));
		} else if At.extension().is_some_and(|Extension| Extension == "rs") {
			if let Ok(Text) = std::fs::read_to_string(&At) {
				Out.push_str(&Text);

				Out.push('\n');
			}
		}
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

	let Sources = format!(
		"{Dispatch}\n{}",
		Handler_Sources(
			&Root.join("Configuration/Source/IPC/WindServiceHandlers")
		)
	);

	let Vocabulary_Text = std::fs::read_to_string(
		Land.join("Substrate/Store/Source/Vocabulary.rs"),
	)
	.expect("Vocabulary.rs");

	let Served: BTreeSet<&str> =
		Registry::CHANNELS.iter().map(|Row| Row.1).collect();

	let Values: std::collections::BTreeMap<String, String> =
		Vocabulary(&Vocabulary_Text).into_iter().collect();

	let mut Used_Constants = BTreeSet::new();

	let Const_Marker = "Store::Vocabulary::IPC::";

	let mut Index = 0;

	while let Some(Offset) = Sources[Index..].find(Const_Marker) {
		let Start = Index + Offset + Const_Marker.len();

		let End = Sources[Start..]
			.find(|Char:char| !(Char.is_ascii_alphanumeric() || Char == '_'))
			.map(|Offset| Start + Offset)
			.unwrap_or(Sources.len());

		Used_Constants.insert(Sources[Start..End].to_string());

		Index = End;
	}

	let Event_Only = Dispatch.contains("event-only channel");

	let Wind_Commands = Commands(&Wind);

	let mut Checked = 0usize;

	let mut Unhandled:Vec<String> = Vec::new();

	for Command in Wind_Commands {
		let Some((Prefix, Method)) = Command.split_once(':') else {
			continue;
		};

		if !Served.contains(Prefix) {
			continue;
		}

		Checked += 1;

		let By_Literal = Sources.contains(&format!("\"{Command}\""));

		let By_Tuple = Sources
			.contains(&format!("(\"{Prefix}\", \"{Method}\")"));

		let By_Method_Literal = Sources.contains(&format!("\"{Method}\""));

		let By_Constant = Used_Constants.iter().any(|Name| {
			Values
				.get(Name)
				.is_some_and(|Value_| Value_ == &Command)
		});

		let By_Event_Only =
			Event_Only && Prefix == "profileStorageListener";

		if !(By_Literal
			|| By_Tuple
			|| By_Method_Literal
			|| By_Constant
			|| By_Event_Only)
		{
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
