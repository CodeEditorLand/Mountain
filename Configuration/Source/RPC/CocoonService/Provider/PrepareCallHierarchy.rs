//! `PrepareCallHierarchy` gRPC RPC handler.
//!
//! The entry-point call for VS Code's call hierarchy feature. Mountain calls
//! this with `uri + position`; Cocoon's `$prepareCallHierarchyItems` dispatch
//! asks the registered provider to return the root `CallHierarchyItem` at that
//! location. Without this step the incoming/outgoing calls panels are always
//! empty even when the provider is correctly registered.
use serde_json::Value;
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	CallHierarchyCall,
	CallHierarchyItem,
	ProvideCallHierarchyRequest,
	ProvideCallHierarchyResponse,
};

use crate::{
	RPC::CocoonService::Provider::JSONMap,
	RPC::CocoonService::CocoonServiceImpl,
	dev_log,
};

fn JSONToItem(ItemValue:&Value) -> CallHierarchyItem {
	let Fields = JSONMap::Item(ItemValue);

	CallHierarchyItem {
		name:Fields.Name,

		kind:Fields.Kind,

		uri:Fields.URI,

		range:Fields.Range,

		selection_range:Fields.SelectionRange,

		detail:Fields.Detail,
	}
}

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

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let PositionDTO_ = CommonLibrary::LanguageFeature::DTO::Position::Struct {
		LineNumber:Line,

		Column:Character,
	};

	let Forward =
		Service.environment.PrepareCallHierarchy(DocumentURI, PositionDTO_);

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
