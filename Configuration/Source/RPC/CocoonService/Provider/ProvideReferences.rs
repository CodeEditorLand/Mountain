//! # LibraryMountain::RPC::CocoonService::Provider::ProvideReferences: find references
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
//! - `Fn(&CocoonServiceImpl, ProvideReferencesRequest) ->
//!   Result<Response<ProvideReferencesResponse>, Status>`: runs the registered
//!   `ProvideReferences` provider at `uri`/`position` with `includeDeclaration:
//!   true` and maps each result into a proto `Location`.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"References
//!   failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - Cancellation and `Ok(None)` return an empty location list.
//! - The declaration is always included; there is no flag to exclude it.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	Location,
	Position,
	ProvideReferencesRequest,
	ProvideReferencesResponse,
	Range,
	Uri,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Resolves references and maps them to proto `Location`s.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideReferencesRequest,
) -> Result<Response<ProvideReferencesResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing references for provider {}",
		Request.provider_handle
	);

	let Position_ = Request.position.as_ref();

	let Forward = Service.Environment.ProvideReferences(
		Url::parse(
			Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
		)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
		Common::LanguageFeature::DTO::Position::Struct {
			Column:Position_.map(|P| P.character).unwrap_or(0),

			LineNumber:Position_.map(|P| P.line).unwrap_or(0),
		},
		json!({ "includeDeclaration": true }),
	);

	let Outcome = M!(Take_Some_Or(
		Service.RunCancellable("ProvideReferences", Forward).await,
		Outcome,
		{
			return Ok(Response::new(ProvideReferencesResponse {
				locations:Vec::new(),
			}));
		}
	));

	match Outcome {
		Ok(Some(Locations)) => {
			Ok(Response::new(ProvideReferencesResponse {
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
			Ok(Response::new(ProvideReferencesResponse {
				locations:Vec::new(),
			}))
		},

		Err(Error) => {
			Err(Status::internal(format!("References failed: {}", Error)))
		},
	}
}
