//! # Mountain::RPC::CocoonService::Provider::PrepareTypeHierarchy
//!
//! ## What this is
//!
//! `PrepareTypeHierarchy` gRPC handler: resolves the root `TypeHierarchyItem`
//! at a position (accepting an array or single object) and maps JSON fields
//! into the gRPC `TypeHierarchyItem` shape.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"prepare type hierarchy failed: …"`; cancellation
//!   and `None` yield the default empty response.
use serde_json::Value;
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	ProvideTypeHierarchyRequest,
	ProvideTypeHierarchyResponse,
	TypeHierarchyItem,
};

use crate::{
	RPC::CocoonService::{CocoonServiceImpl, Provider::JSONMap},
	dev_log,
};

fn JSONToItem(ItemValue:&Value) -> TypeHierarchyItem {
	let Fields = JSONMap::Item(ItemValue);

	TypeHierarchyItem {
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

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let PositionDTO_ = CommonLibrary::LanguageFeature::DTO::Position::Struct {
		LineNumber:Line,

		Column:Character,
	};

	let Forward =
		Service.environment.PrepareTypeHierarchy(DocumentURI, PositionDTO_);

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
