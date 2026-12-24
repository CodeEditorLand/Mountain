//! # LibraryMountain::Test::ChannelCoverage::Support::Commands: shared test helper

use std::{collections::BTreeSet, path::Path};
use LibraryMountain::IPC::ChannelServer::Registry;
use crate::Support::Handler_Sources::Fn as Handler_Sources;
use crate::Support::Starts_With_Prefixes::Fn as Starts_With_Prefixes;
use crate::Support::Vocabulary::Fn as Vocabulary;

/// Extracts every `"prefix:method"` literal from `Text`.
pub fn Fn(Text:&str) -> Vec<String> {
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
					&& Part.bytes().all(|Byte| {
						Byte.is_ascii_alphanumeric() || Byte == b'_'
					})
			};

			if Valid(Prefix) && Valid(Method) {
				Out.push(Literal.to_string());
			}
		}

		Index = End + 1;
	}

	Out
}
