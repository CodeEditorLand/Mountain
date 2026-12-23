//! # LibraryMountain::RPC::CocoonService::FileSystem::FindTextInFiles: search text
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<FindTextInFilesResponse>,
//!   Status>`: runs a case-insensitive, non-regex, non-whole-word literal
//!   search through `Search::Trait::TextSearch` with `maxResults: 1000` and
//!   include/exclude options, and maps each `FileMatch` into proto `TextMatch`
//!   entries.
//! - `MUST` convert the provider's 1-based `lineNumber` to a 0-based `Line`
//!   with `saturating_sub(1)`.
//! - `MUST` highlight the whole preview line (`0..preview.chars().count()`)
//!   when the provider reports empty `columns`.
//! - Refuses an empty `pattern` with an empty response without calling the
//!   provider (mechanism: early `return` on `Request.pattern.is_empty()`).
//! - Refuses a provider failure with `Status::internal("find_text_in_files:
//!   ...")` (mechanism: `map_err`).
//!
//! ## Limits
//!
//! - Does not report malformed `FileMatch` entries: missing fields default to
//!   empty strings, zero line/column values and empty lists.
//! - Does not report a file entry with an empty `resource`: it is skipped.
//! - Does not cap the returned matches itself; it passes `maxResults: 1000` to
//!   the provider.
//! - Delegates to `Search::Trait::TextSearch`, which walks local workspace
//!   roots; extension file-system provider schemes are not searched.
use serde_json::{Value, json};
use tonic::{Response, Status};
use Common::{Search, Search::Trait as _};
use Vine::Generated::{
	FindTextInFilesRequest,
	FindTextInFilesResponse,
	Position,
	Range,
	TextMatch,
	Uri,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Searches workspace files for a literal pattern and maps matches to
/// proto `TextMatch` entries.
///
/// # Errors
///
/// Returns `Status::internal` when the search provider fails.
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

	let Results = Service
		.Environment
		.TextSearch(json!({
		"isCaseSensitive": false,
		"isRegExp": false,
		"isWordMatch": false,
		"pattern": Request.pattern,
	}), json!({
		"exclude": if Request.exclude.is_empty() { Value::Null } else { json!(Request.exclude) },
		"include": if Request.include.is_empty() { Value::Null } else { json!(Request.include) },
		"maxResults": 1000,
	}))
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

			// Empty `columns` means the provider could not map a match into
			// the preview (for example a match beyond the preview cap);
			// highlight the whole preview line instead.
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
					preview:Preview.to_string(),
					range:Some(Range {
						end:Some(Position { character:End, line:Line }),
						start:Some(Position { character:Start, line:Line }),
					}),
					uri:Some(Uri { value:Resource.to_string() }),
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
