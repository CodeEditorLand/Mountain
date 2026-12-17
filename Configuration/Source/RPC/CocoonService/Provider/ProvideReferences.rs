//! # Mountain::RPC::CocoonService::Provider::ProvideReferences
//!
//! ## What this is
//!
//! Resolves "find references" via the registered provider (with
//! `includeDeclaration: true`) and maps each result into the gRPC `Location`
//! shape (`uri`, `range`).
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"References failed: …"`; cancellation and `None`
//!   yield an empty location list.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	Location,
	Position,
	ProvideReferencesRequest,
	ProvideReferencesResponse,
	Range,
	Uri,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideReferencesRequest,
) -> Result<Response<ProvideReferencesResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing references for provider {}",
		Request.provider_handle
	);

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Position_ = Request.position.as_ref();

	let PositionDTO_ = CommonLibrary::LanguageFeature::DTO::Position::Struct {
		LineNumber:Position_.map(|P| P.line).unwrap_or(0),

		Column:Position_.map(|P| P.character).unwrap_or(0),
	};

	let ContextDTO = json!({ "includeDeclaration": true });

	let Forward = Service.environment.ProvideReferences(
		DocumentURI,
		PositionDTO_,
		ContextDTO,
	);

	let Outcome =
		match Service.RunCancellable("ProvideReferences", Forward).await {
			Some(Outcome) => Outcome,

			None => {
				return Ok(Response::new(ProvideReferencesResponse {
					locations:Vec::new(),
				}));
			},
		};

	match Outcome {
		Ok(Some(Locations)) => {
			let Mapped = Locations
				.iter()
				.map(|Loc| {
					Location {
						uri:Some(Uri { value:Loc.URI.to_string() }),
						range:Some(Range {
							start:Some(Position {
								line:Loc.Range.StartLineNumber,
								character:Loc.Range.StartColumn,
							}),
							end:Some(Position {
								line:Loc.Range.EndLineNumber,
								character:Loc.Range.EndColumn,
							}),
						}),
					}
				})
				.collect();

			Ok(Response::new(ProvideReferencesResponse { locations:Mapped }))
		},

		Ok(None) => {
			Ok(Response::new(ProvideReferencesResponse {
				locations:Vec::new(),
			}))
		},

		Err(Error) => {
			Err(Status::internal(format!("References failed: {}", Error)))
		},
	}
}
