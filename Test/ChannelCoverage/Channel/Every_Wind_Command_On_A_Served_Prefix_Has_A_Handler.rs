//! # LibraryMountain::Test::ChannelCoverage::Channel::Every_Wind_Command_On_A_Served_Prefix_Has_A_Handler: Every_Wind_Command_On_A_Served_Prefix_Has_A_Handler

use std::{collections::BTreeSet, path::Path};
use LibraryMountain::IPC::ChannelServer::Registry;
use crate::Support::Commands::Fn as Commands;
use crate::Support::Handler_Sources::Fn as Handler_Sources;
use crate::Support::Starts_With_Prefixes::Fn as Starts_With_Prefixes;
use crate::Support::Vocabulary::Fn as Vocabulary;

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Land = Root.join("../..");

	let Wind = std::fs::read_to_string(
		Land.join("Element/Wind/Source/IPC/Channel.ts"),
	)
	.expect("Wind Channel.ts");

	let Dispatch =
		std::fs::read_to_string(Root.join(
			"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
		))
		.expect("DispatchMatch.rs");

	let Sources = format!(
		"{Dispatch}\n{}",
		Handler_Sources(
			&Root.join("Configuration/Source/IPC/WindServiceHandlers")
		)
	);

	let Vocabulary_Text = std::fs::read_to_string(
		Land.join("Substrate/Store/Source/Foundation/Vocabulary.rs"),
	)
	.expect("Vocabulary.rs");

	let Served:BTreeSet<&str> =
		Registry::Channels::Const.iter().map(|Row| Row.1).collect();

	let Values:std::collections::BTreeMap<String, String> =
		Vocabulary(&Vocabulary_Text).into_iter().collect();

	let mut Used_Constants = BTreeSet::new();

	let Const_Marker = "Store::Foundation::Vocabulary::IPC::";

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

		let By_Constant = Used_Constants.iter().any(|Name| {
			Values.get(Name).is_some_and(|Value_| Value_ == &Command)
		});

		if !(By_Literal
			|| Sources.contains(&format!("(\"{Prefix}\", \"{Method}\")"))
			|| Sources.contains(&format!("\"{Method}\""))
			|| By_Constant
			|| (Event_Only && Prefix == "profileStorageListener"))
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
