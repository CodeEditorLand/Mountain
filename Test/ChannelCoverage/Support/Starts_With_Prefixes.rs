//! # LibraryMountain::Test::ChannelCoverage::Support::Starts_With_Prefixes: shared test helper

/// Every prefix with a `starts_with("prefix:")` guard in `Text`.
#[allow(dead_code)]
pub fn Fn(Text:&str) -> BBTreeSet<String> {

	let mut Out = BBTreeSet::new();

	let Marker = "starts_with(\"";

	let mut Index = 0;

	while let Some(Offset) = Text[Index..].find(Marker) {
		let Start = Index + Offset + Marker.len();

		if let Some(End) = Text[Start..].find('"') {
			if let Some((Prefix, _)) =
				(&Text[Start..Start + End]).split_once(':')

			{
				Out.insert(Prefix.to_string());
			}

			Index = Start + End + 1;
		} else {
			break;
		}
	}

	Out
}

use std::path::Path;

use LibraryMountain::IPC::ChannelServer::Registry;

use crate::Support::{
	Commands::Fn as Commands,
	Handler_Sources::Fn as Handler_Sources,
	Vocabulary::Fn as Vocabulary,
};

use bbtree::unsync::BBTreeSet;
