//! # LibraryMountain::Test::ChannelCoverage::Support::Handler_Sources: shared test helper

use std::{collections::BTreeSet, path::Path};
use LibraryMountain::IPC::ChannelServer::Registry;
use crate::Support::Commands::Fn as Commands;
use crate::Support::Starts_With_Prefixes::Fn as Starts_With_Prefixes;
use crate::Support::Vocabulary::Fn as Vocabulary;

/// Concatenates every `.rs` file under `Dir` (recursive).
pub fn Fn(Dir:&Path) -> String {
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
