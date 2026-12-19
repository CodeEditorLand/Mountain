//! # Mountain::RPC::CocoonService::Provider::ProvideDefinition
//!
//! ## What this is
//!
//! Resolves "go to definition" via the registered provider and maps each result
//! location into the gRPC `Location` shape (`uri`, `range`).
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Definition failed: …"`; cancellation and `None`
//!   yield an empty location list.
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	Location,
	Position,
	ProvideDefinitionRequest,
	ProvideDefinitionResponse,
	Range,
	Uri,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideDefinitionRequest,
) -> Result<Response<ProvideDefinitionResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing definition for provider {}",
		Request.provider_handle
	);

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Position_ = Request.position.as_ref();

	let PositionDTO_ = Common::LanguageFeature::DTO::Position::Struct {
		Column:Position_.map(|P| P.character).unwrap_or(0),

		LineNumber:Position_.map(|P| P.line).unwrap_or(0),
	};

	let Forward =
		Service.environment.ProvideDefinition(DocumentURI, PositionDTO_);

	let Outcome = M!(Take_Some_Or(
		Service.RunCancellable("ProvideDefinition", Forward).await,
		Outcome,
		{
			return Ok(Response::new(ProvideDefinitionResponse {
				locations:Vec::new(),
			}));
		}
	));

	match Outcome {
		Ok(Some(Locations)) => {
			let Mapped = Locations
				.iter()
				.map(|Loc| {
					Location {
						range:Some(Range {
							end:Some(Position {
								character:Loc.Range.EndColumn,
								line:Loc.Range.EndLineNumber,
							}),
							start:Some(Position {
								character:Loc.Range.StartColumn,
								line:Loc.Range.StartLineNumber,
							}),
						}),
						uri:Some(Uri { value:Loc.URI.to_string() }),
					}
				})
				.collect();

			Ok(Response::new(ProvideDefinitionResponse { locations:Mapped }))
		},

		Ok(None) => {
			Ok(Response::new(ProvideDefinitionResponse {
				locations:Vec::new(),
			}))
		},

		Err(Error) => {
			Err(Status::internal(format!("Definition failed: {}", Error)))
		},
	}
}
