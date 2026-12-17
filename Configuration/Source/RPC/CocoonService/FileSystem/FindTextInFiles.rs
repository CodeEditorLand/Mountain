//! # Mountain::RPC::CocoonService::FileSystem::FindTextInFiles
//!
//! ## What this is
//!
//! Workspace text search delegated to `Search::Provider::Trait::TextSearch`
//! (ripgrep-backed, literal pattern, `maxResults` 1000) mapping each
//! `FileMatch` into proto `TextMatch` entries; 1-based provider line numbers
//! become 0-based, and empty `columns` highlights the whole preview line.
//!
//! ## What it refuses
//!
//! - An empty pattern: empty response; provider errors: `Status::internal`
//!   `"find_text_in_files: …"`.
use serde_json::{Value, json};
use tonic::{Response, Status};
use CommonLibrary::{Search, Search::Provider::Trait as _};
use ::Vine::Generated::{
	FindTextInFilesRequest,
	FindTextInFilesResponse,
	Position,
	Range,
	TextMatch,
	Uri,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:FindTextInFilesRequest,
) -> Result<Response<FindTextInFilesResponse>, Status> {
	if Request.pattern.is_empty() {
		return Ok(Response::new(FindTextInFilesResponse::default()));
	}

	dev_log!(
		"cocoon",
		"[CocoonService] find_text_in_files: pattern='{}'",
		Request.pattern
	);

	let QueryValue = json!({
		"pattern": Request.pattern,
		"isRegExp": false,
		"isCaseSensitive": false,
		"isWordMatch": false,
	});

	let OptionsValue = json!({
		"include": if Request.include.is_empty() { Value::Null } else { json!(Request.include) },
		"exclude": if Request.exclude.is_empty() { Value::Null } else { json!(Request.exclude) },
		"maxResults": 1000,
	});

	let Results = Service
		.environment
		.TextSearch(QueryValue, OptionsValue)
		.await
		.map_err(|Error| {
			Status::internal(format!("find_text_in_files: {}", Error))
		})?;

	let mut Matches:Vec<TextMatch> = Vec::new();

	for FileMatch in M!(Results |> Arrayed |> Map(|A| A.as_slice()) |> Default)
	{
		let Resource = M!(FileMatch |> Key("resource") |> Texted |> Or(""));

		if Resource.is_empty() {
			continue;
		}

		let FileMatches = M!(FileMatch
			|> Key("matches")
			|> Listed
			|> Map(|A| A.as_slice())
			|> Default);

		for Match in FileMatches {
			let Preview = M!(Match |> Key("preview") |> Texted |> Or(""));

			// `lineNumber` is 1-based from the provider; proto positions
			// are 0-based.
			let Line = M!(Match |> Key("lineNumber") |> Numbered |> Or(1))
				.saturating_sub(1) as u32;

			let Columns = M!(Match
				|> Key("columns")
				|> Listed
				|> Map(|A| A.as_slice())
				|> Default);

			// Empty `columns` means match-position lookup failed in the
			// provider; highlight the whole preview line instead.
			let Ranges:Vec<(u32, u32)> = if Columns.is_empty() {
				vec![(0, Preview.chars().count() as u32)]
			} else {
				Columns
					.iter()
					.map(|C| {
						(
							M!(C |> Key("start") |> Numbered |> Default) as u32,
							M!(C |> Key("end") |> Numbered |> Default) as u32,
						)
					})
					.collect()
			};

			for (Start, End) in Ranges {
				Matches.push(TextMatch {
					uri:Some(Uri { value:Resource.to_string() }),
					range:Some(Range {
						start:Some(Position { line:Line, character:Start }),
						end:Some(Position { line:Line, character:End }),
					}),
					preview:Preview.to_string(),
				});
			}
		}
	}

	dev_log!(
		"cocoon",
		"[CocoonService] find_text_in_files: {} matches for '{}'",
		Matches.len(),
		Request.pattern
	);

	Ok(Response::new(FindTextInFilesResponse { matches:Matches }))
}
