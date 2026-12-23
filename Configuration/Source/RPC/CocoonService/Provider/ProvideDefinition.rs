//! # LibraryMountain::RPC::CocoonService::Provider::ProvideDefinition: go to definition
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
//! - `Fn(&CocoonServiceImpl, ProvideDefinitionRequest) ->
//!   Result<Response<ProvideDefinitionResponse>, Status>`: runs the registered
//!   `ProvideDefinition` provider at `uri`/`position` and maps each result
//!   location into a proto `Location` (`uri`, `range`).
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Definition
//!   failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - Cancellation and `Ok(None)` return an empty location list.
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

/// Resolves go-to-definition locations and maps them to proto `Location`s.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideDefinitionRequest,
) -> Result<Response<ProvideDefinitionResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing definition for provider {}",
		Request.provider_handle
	);

	let Position_ = Request.position.as_ref();

	let Forward = Service.Environment.ProvideDefinition(
		Url::parse(
			Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
		)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
		Common::LanguageFeature::DTO::Position::Struct {
			Column:Position_.map(|P| P.character).unwrap_or(0),

			LineNumber:Position_.map(|P| P.line).unwrap_or(0),
		},
	);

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
			Ok(Response::new(ProvideDefinitionResponse {
				locations:Locations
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
					.collect(),
			}))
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
