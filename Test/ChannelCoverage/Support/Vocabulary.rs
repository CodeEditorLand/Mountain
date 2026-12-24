//! # LibraryMountain::Test::ChannelCoverage::Support::Vocabulary: shared test helper

use std::{collections::BTreeSet, path::Path};
use LibraryMountain::IPC::ChannelServer::Registry;
use crate::Support::Commands::Fn as Commands;
use crate::Support::Handler_Sources::Fn as Handler_Sources;
use crate::Support::Starts_With_Prefixes::Fn as Starts_With_Prefixes;

/// Parses `pub const Name:&str = "value";` rows from `Text` (allowing line
/// breaks between `=` and the string literal).
pub fn Fn(Text:&str) -> Vec<(String, String)> {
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

		Out.push((Name, Text[Value_Start..Value_Start + End].to_string()));

		Index = Value_Start + End + 1;
	}

	Out
}
