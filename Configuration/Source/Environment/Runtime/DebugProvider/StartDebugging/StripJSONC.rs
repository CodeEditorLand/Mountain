//! # LibraryMountain::Environment::Runtime::DebugProvider::StartDebugging::StripJSONC: strips JSONC `//`/`/* */` comments and trailing commas so `serde_json` can parse `.vscode/launch.json`

/// Strips JSONC `//`/`/* */` comments and trailing commas so `serde_json` can
/// parse `.vscode/launch.json`.
pub(crate) fn Fn(Text: &str) -> String {
	let Source: Vec<char> = Text.chars().collect();

	let mut WithoutComments = String::with_capacity(Text.len());

	let mut Index = 0usize;

	let mut InString = false;

	let mut Escaped = false;

	while Index < Source.len() {
		let Current = Source[Index];

		if InString {
			WithoutComments.push(Current);

			if Escaped {
				Escaped = false;
			} else if Current == '\\' {
				Escaped = true;
			} else if Current == '"' {
				InString = false;
			}

			Index += 1;

			continue;
		}

		if Current == '"' {
			InString = true;

			WithoutComments.push(Current);

			Index += 1;

			continue;
		}

		if Current == '/' && Index + 1 < Source.len() {
			if Source[Index + 1] == '/' {
				Index += 2;

				while Index < Source.len() && Source[Index] != '\n' {
					Index += 1;
				}

				continue;
			}

			if Source[Index + 1] == '*' {
				Index += 2;

				while Index + 1 < Source.len()
					&& !(Source[Index] == '*' && Source[Index + 1] == '/')
				{
					Index += 1;
				}

				Index = (Index + 2).min(Source.len());

				continue;
			}
		}

		WithoutComments.push(Current);

		Index += 1;
	}

	let Source: Vec<char> = WithoutComments.chars().collect();

	let mut Clean = String::with_capacity(WithoutComments.len());

	let mut Index = 0usize;

	let mut InString = false;

	let mut Escaped = false;

	while Index < Source.len() {
		let Current = Source[Index];

		if InString {
			Clean.push(Current);

			if Escaped {
				Escaped = false;
			} else if Current == '\\' {
				Escaped = true;
			} else if Current == '"' {
				InString = false;
			}

			Index += 1;

			continue;
		}

		if Current == '"' {
			InString = true;

			Clean.push(Current);

			Index += 1;

			continue;
		}

		if Current == ',' {
			let mut Lookahead = Index + 1;

			while Lookahead < Source.len() && Source[Lookahead].is_whitespace()
			{
				Lookahead += 1;
			}

			if Lookahead < Source.len()
				&& (Source[Lookahead] == '}' || Source[Lookahead] == ']')
			{
				Index += 1;

				continue;
			}
		}

		Clean.push(Current);

		Index += 1;
	}

	Clean
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
