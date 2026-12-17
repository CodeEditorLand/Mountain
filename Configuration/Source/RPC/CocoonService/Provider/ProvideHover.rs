//! # Mountain::RPC::CocoonService::Provider::ProvideHover
//!
//! ## What this is
//!
//! Looks up a hover from the registered provider and joins multiple content
//! pieces with a Markdown horizontal-rule separator (`\n---\n`), mapping the
//! optional range to the gRPC shape.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Hover failed: …"`; cancellation and `None` yield
//!   an empty markdown response.
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	Position,
	ProvideHoverRequest,
	ProvideHoverResponse,
	Range,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let PositionDTO_ = CommonLibrary::LanguageFeature::DTO::Position::Struct {
		LineNumber:Line,

		Column:Character,
	};

	let Forward = Service.environment.ProvideHover(DocumentURI, PositionDTO_);

	let Outcome = match Service.RunCancellable("ProvideHover", Forward).await {
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(ProvideHoverResponse {
				markdown:String::new(),
				range:None,
			}));
		},
	};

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
					start:Some(Position {
						line:R.StartLineNumber,
						character:R.StartColumn,
					}),
					end:Some(Position {
						line:R.EndLineNumber,
						character:R.EndColumn,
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
