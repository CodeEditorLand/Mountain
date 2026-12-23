//! # LibraryMountain::RPC::CocoonService::Provider::ProvideCodeActions: code actions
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
//! - `Fn(&CocoonServiceImpl, ProvideCodeActionsRequest) ->
//!   Result<Response<ProvideCodeActionsResponse>, Status>`: runs the registered
//!   `ProvideCodeActions` provider with the request range and an
//!   empty-diagnostics context, returning an empty `actions` list.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Code actions
//!   failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - The provider result is discarded: no action DTO mapping exists, and
//!   cancellation or success both return an empty list.
//! - `context.diagnostics` is always empty and `context.only` is always `null`.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{ProvideCodeActionsRequest, ProvideCodeActionsResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests code actions and returns an empty `actions` list.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCodeActionsRequest,
) -> Result<Response<ProvideCodeActionsResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing code actions for provider {}",
		Request.provider_handle
	);

	let R = Request.range.as_ref();

	let Forward =
		Service.Environment.ProvideCodeActions(Url::parse(
		Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
	)
	.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?, json!({
		"EndColumn": R.and_then(|R| R.end.as_ref()).map(|P| P.character).unwrap_or(0),
		"EndLineNumber": R.and_then(|R| R.end.as_ref()).map(|P| P.line).unwrap_or(0),
		"StartColumn": R.and_then(|R| R.start.as_ref()).map(|P| P.character).unwrap_or(0),
		"StartLineNumber": R.and_then(|R| R.start.as_ref()).map(|P| P.line).unwrap_or(0),
	}), json!({ "diagnostics": [], "only": null }));

	let Outcome = M!(Take_Some_Or(
		Service.RunCancellable("ProvideCodeActions", Forward).await,
		Outcome,
		{
			return Ok(Response::new(ProvideCodeActionsResponse {
				actions:Vec::new(),
			}));
		}
	));

	match Outcome {
		Ok(_) => {
			Ok(Response::new(ProvideCodeActionsResponse { actions:Vec::new() }))
		},

		Err(Error) => {
			Err(Status::internal(format!("Code actions failed: {}", Error)))
		},
	}
}
