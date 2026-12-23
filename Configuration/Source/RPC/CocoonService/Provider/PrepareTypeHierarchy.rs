//! # LibraryMountain::RPC::CocoonService::Provider::PrepareTypeHierarchy: type-hierarchy root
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
//! - `Fn(&CocoonServiceImpl, ProvideTypeHierarchyRequest) ->
//!   Result<Response<ProvideTypeHierarchyResponse>, Status>`: runs the
//!   registered `PrepareTypeHierarchy` provider at `uri`/`position` and maps
//!   each returned object into a `TypeHierarchyItem`.
//! - `MUST` accept either an array of items or a single object.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"prepare type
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
	ProvideTypeHierarchyRequest,
	ProvideTypeHierarchyResponse,
	TypeHierarchyItem,
};

use crate::{
	RPC::CocoonService::{CocoonServiceImpl, Provider::JSONMap},
	dev_log,
};

/// Maps one extension-host hierarchy item object into a `TypeHierarchyItem`.
fn JSONToItem(ItemValue:&Value) -> TypeHierarchyItem {
	let Field = JSONMap::Item(ItemValue);

	TypeHierarchyItem {
		detail:Field.Detail,

		kind:Field.Kind,

		name:Field.Name,

		range:Field.Range,

		selection_range:Field.SelectionRange,

		uri:Field.URI,
	}
}

/// Resolves the type-hierarchy root items and returns the mapped items.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideTypeHierarchyRequest,
) -> Result<Response<ProvideTypeHierarchyResponse>, Status> {
	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let Position_ = Request.position.as_ref();

	let Line = Position_.map(|P| P.line).unwrap_or(0);

	let Character = Position_.map(|P| P.character).unwrap_or(0);

	dev_log!(
		"provider",
		"PrepareTypeHierarchy handle={} uri={} line={} char={}",
		Request.provider_handle,
		URI,
		Line,
		Character
	);

	let Forward = Service.Environment.PrepareTypeHierarchy(
		Url::parse(URI).map_err(|E| {
			Status::invalid_argument(format!("Invalid URI: {}", E))
		})?,
		Common::LanguageFeature::DTO::Position::Struct {
			Column:Character,

			LineNumber:Line,
		},
	);

	let Outcome = match Service
		.RunCancellable("PrepareTypeHierarchy", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(ProvideTypeHierarchyResponse::default()));
		},
	};

	match Outcome {
		Ok(Some(Items)) => {
			let Slice:&[Value] = M!(Items |> Arrayed |> Map(|A| A.as_slice()))
				.unwrap_or_else(|| std::slice::from_ref(&Items));

			let Mapped:Vec<TypeHierarchyItem> = Slice
				.iter()
				.filter(|I| I.is_object())
				.map(JSONToItem)
				.collect();

			dev_log!(
				"provider",
				"PrepareTypeHierarchy result handle={} items={}",
				Request.provider_handle,
				Mapped.len()
			);

			Ok(Response::new(ProvideTypeHierarchyResponse { items:Mapped }))
		},

		Ok(None) => Ok(Response::new(ProvideTypeHierarchyResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!(
				"prepare type hierarchy failed: {}",
				Error
			)))
		},
	}
}
