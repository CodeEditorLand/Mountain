//! # LibraryMountain::RPC::CocoonService::Provider::ProvideHover: hover content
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
//! - `Fn(&CocoonServiceImpl, ProvideHoverRequest) ->
//!   Result<Response<ProvideHoverResponse>, Status>`: runs the registered
//!   `ProvideHover` provider at `uri`/`position`, joins content values with
//!   `\n---\n` into `markdown` and maps the optional range.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Hover failed:
//!   "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - Cancellation and `Ok(None)` return an empty markdown string and no range.
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	Position,
	ProvideHoverRequest,
	ProvideHoverResponse,
	Range,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Returns hover markdown joined from the provider's content values.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideHoverRequest,
) -> Result<Response<ProvideHoverResponse>, Status> {
	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let Position_ = Request.position.as_ref();

	let Line = Position_.map(|P| P.line).unwrap_or(0);

	let Character = Position_.map(|P| P.character).unwrap_or(0);

	dev_log!(
		"provider",
		"ProvideHover entry handle={} uri={} line={} char={}",
		Request.provider_handle,
		URI,
		Line,
		Character
	);

	let Forward = Service.Environment.ProvideHover(
		Url::parse(URI).map_err(|E| {
			Status::invalid_argument(format!("Invalid URI: {}", E))
		})?,
		Common::LanguageFeature::DTO::Position::Struct {
			Column:Character,

			LineNumber:Line,
		},
	);

	let Outcome = M!(Take_Some_Or(
		Service.RunCancellable("ProvideHover", Forward).await,
		Outcome,
		{
			return Ok(Response::new(ProvideHoverResponse {
				markdown:String::new(),
				range:None,
			}));
		}
	));

	match Outcome {
		Ok(Some(Hover)) => {
			let Markdown = Hover
				.Contents
				.iter()
				.map(|C| C.Value.as_str())
				.collect::<Vec<_>>()
				.join("\n---\n");

			let RangeOption = Hover.Range.map(|R| {
				Range {
					end:Some(Position {
						character:R.EndColumn,
						line:R.EndLineNumber,
					}),
					start:Some(Position {
						character:R.StartColumn,
						line:R.StartLineNumber,
					}),
				}
			});

			dev_log!(
				"provider",
				"ProvideHover result handle={} contents_len={} hasRange={}",
				Request.provider_handle,
				Markdown.len(),
				RangeOption.is_some()
			);

			Ok(Response::new(ProvideHoverResponse {
				markdown:Markdown,
				range:RangeOption,
			}))
		},

		Ok(None) => {
			dev_log!(
				"provider",
				"ProvideHover result handle={} (no provider)",
				Request.provider_handle
			);

			Ok(Response::new(ProvideHoverResponse {
				markdown:String::new(),
				range:None,
			}))
		},

		Err(Error) => {
			dev_log!(
				"provider",
				"warn: ProvideHover failed handle={} err={}",
				Request.provider_handle,
				Error
			);

			Err(Status::internal(format!("Hover failed: {}", Error)))
		},
	}
}
