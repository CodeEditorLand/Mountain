//! # LibraryMountain::Test::ChannelCoverage::Support::Starts_With_Prefixes: shared test helper

use std::{collections::BTreeSet, path::Path};
use LibraryMountain::IPC::ChannelServer::Registry;
use crate::Support::Commands::Fn as Commands;
use crate::Support::Handler_Sources::Fn as Handler_Sources;
use crate::Support::Vocabulary::Fn as Vocabulary;

/// Every prefix with a `starts_with("prefix:")` guard in `Text`.
#[allow(dead_code)]
pub fn Fn(Text:&str) -> BTreeSet<String> {
	let mut Out = BTreeSet::new();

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
