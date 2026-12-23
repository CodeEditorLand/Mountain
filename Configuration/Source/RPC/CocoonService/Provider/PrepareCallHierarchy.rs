//! # LibraryMountain::RPC::CocoonService::Provider::PrepareCallHierarchy: call-hierarchy root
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
//! - `Fn(&CocoonServiceImpl, ProvideCallHierarchyRequest) ->
//!   Result<Response<ProvideCallHierarchyResponse>, Status>`: runs the
//!   registered `PrepareCallHierarchy` provider at `uri`/`position` and wraps
//!   each returned object in a `CallHierarchyCall` with empty `from_ranges`.
//! - `MUST` accept either an array of items or a single object.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"prepare call
//!   hierarchy failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - Cancellation and `Ok(None)` return the default empty response.
//! - Non-object entries in an item array are skipped.
//!
//! Implementation detail: `JSONToItem` maps one item for `Fn`.
use serde_json::Value;
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	CallHierarchyCall,
	CallHierarchyItem,
	ProvideCallHierarchyRequest,
	ProvideCallHierarchyResponse,
};

use crate::{
	RPC::CocoonService::{CocoonServiceImpl, Provider::JSONMap},
	dev_log,
};

/// Maps one extension-host hierarchy item object into a `CallHierarchyItem`.
fn JSONToItem(ItemValue:&Value) -> CallHierarchyItem {
	let Field = JSONMap::Item(ItemValue);

	CallHierarchyItem {
		detail:Field.Detail,

		kind:Field.Kind,

		name:Field.Name,

		range:Field.Range,

		selection_range:Field.SelectionRange,

		uri:Field.URI,
	}
}

/// Resolves the call-hierarchy root items and returns one call per object.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCallHierarchyRequest,
) -> Result<Response<ProvideCallHierarchyResponse>, Status> {
	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let Position_ = Request.position.as_ref();

	let Line = Position_.map(|P| P.line).unwrap_or(0);

	let Character = Position_.map(|P| P.character).unwrap_or(0);

	dev_log!(
		"provider",
		"PrepareCallHierarchy handle={} uri={} line={} char={}",
		Request.provider_handle,
		URI,
		Line,
		Character
	);

	let Forward = Service.Environment.PrepareCallHierarchy(
		Url::parse(URI).map_err(|E| {
			Status::invalid_argument(format!("Invalid URI: {}", E))
		})?,
		Common::LanguageFeature::DTO::Position::Struct {
			Column:Character,

			LineNumber:Line,
		},
	);

	let Outcome = match Service
		.RunCancellable("PrepareCallHierarchy", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(ProvideCallHierarchyResponse::default()));
		},
	};

	match Outcome {
		Ok(Some(Items)) => {
			let Slice:&[Value] = M!(Items |> Arrayed |> Map(|A| A.as_slice()))
				.unwrap_or_else(|| std::slice::from_ref(&Items));

			let Calls:Vec<CallHierarchyCall> = Slice
				.iter()
				.filter(|I| I.is_object())
				.map(|I| {
					CallHierarchyCall {
						from_or_to:Some(JSONToItem(I)),
						from_ranges:Vec::new(),
					}
				})
				.collect();

			dev_log!(
				"provider",
				"PrepareCallHierarchy result handle={} items={}",
				Request.provider_handle,
				Calls.len()
			);

			Ok(Response::new(ProvideCallHierarchyResponse { calls:Calls }))
		},

		Ok(None) => Ok(Response::new(ProvideCallHierarchyResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!(
				"prepare call hierarchy failed: {}",
				Error
			)))
		},
	}
}
