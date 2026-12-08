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
	Position,
	ProvideCallHierarchyRequest,
	ProvideCallHierarchyResponse,
	Range,
	Uri,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Maps a serialized `vscode.URI` (object with `external`/`scheme`/`path`
/// fields, or a plain string) into the proto `URI`.
fn JSONToURI(URIValue:Option<&Value>) -> Option<Uri> {
	let V = URIValue?;

	match V.as_str() {
	Some(S) => {
			return Some(Uri { value:S.to_string() });
	
	},

	None => {}}

	match V.get("external").and_then(|E| E.as_str()) {
	Some(External) => {
			return Some(Uri { value:External.to_string() });
	
	},

	None => {}}

	let Scheme = V.get("scheme").and_then(|S| S.as_str()).unwrap_or("file");

	let Authority = V.get("authority").and_then(|A| A.as_str()).unwrap_or("");

	let Path = V.get("path").and_then(|P| P.as_str()).unwrap_or("");

	if Path.is_empty() {
		return None;
	}

	Some(Uri { value:format!("{}://{}{}", Scheme, Authority, Path) })
}

fn JSONToPosition(PositionValue:&Value) -> Position {
	Position {
		line:PositionValue
			.get("line")
			.or_else(|| PositionValue.get("Line"))
			.and_then(|L| L.as_u64())
			.unwrap_or(0) as u32,

		character:PositionValue
			.get("character")
			.or_else(|| PositionValue.get("Character"))
			.and_then(|C| C.as_u64())
			.unwrap_or(0) as u32,
	}
}

/// Maps a serialized `vscode.Range` into the proto `Range`. extHostTypes
/// `Range.toJSON()` emits a `[start, end]` pair; plain provider objects
/// use `{ start, end }`.
fn JSONToRange(RangeValue:Option<&Value>) -> Option<Range> {
	let V = RangeValue?;

	let (Start, End) = match V.as_array() {
	Some(Pair) => {
			(Pair.first()?, Pair.get(1)?)
	
	},

	None => {
			(V.get("start")?, V.get("end")?)
	
	}};

	Some(Range {
		start:Some(JSONToPosition(Start)),
		end:Some(JSONToPosition(End)),
	})
}

fn JSONToItem(ItemValue:&Value) -> CallHierarchyItem {
	CallHierarchyItem {
		name:ItemValue
			.get("name")
			.and_then(|N| N.as_str())
			.unwrap_or("")
			.to_string(),

		kind:ItemValue.get("kind").and_then(|K| K.as_u64()).unwrap_or(0) as u32,

		uri:JSONToURI(ItemValue.get("uri")),

		range:JSONToRange(ItemValue.get("range")),

		selection_range:JSONToRange(ItemValue.get("selectionRange")),

		detail:ItemValue
			.get("detail")
			.and_then(|D| D.as_str())
			.unwrap_or("")
			.to_string(),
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
			let Calls:Vec<CallHierarchyCall> = Items
				.as_array()
				.map(|A| A.as_slice())
				.unwrap_or_else(|| std::slice::from_ref(&Items))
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
